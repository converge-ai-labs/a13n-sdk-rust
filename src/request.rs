//! Request dispatch and the cursor loop shared by generated builders.
use crate::{
    BinaryResponse, Client, Error, ProtocolError, ProtocolKind, UploadFile,
    client::{Response, text_header},
    resources::query,
};
use bytes::{Bytes, BytesMut};
use futures_util::{Stream, TryStreamExt, stream};
use reqwest::{Method, RequestBuilder, StatusCode, header::HeaderMap};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashSet},
    time::Duration,
};
use tokio::time::Instant;

/// HTTP evidence for a request, together with its decoded value.
#[derive(Clone, Debug)]
pub struct RawResponse<T> {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub request_id: Option<String>,
    pub value: T,
}
impl<T> RawResponse<T> {
    /// The entity tag supplied by the Service, when present.
    pub fn etag(&self) -> Option<&str> {
        text_header(&self.headers, "etag")
    }

    pub(crate) fn new(status: StatusCode, headers: HeaderMap, value: T) -> Self {
        Self {
            status,
            request_id: text_header(&headers, "x-request-id").map(str::to_owned),
            headers,
            value,
        }
    }
}

#[derive(Clone)]
pub(crate) struct Binding {
    pub client: Client,
    pub ids: Vec<String>,
}
impl Binding {
    pub fn root(client: Client) -> Self {
        Self {
            client,
            ids: Vec::new(),
        }
    }
    pub fn select(&self, id: String) -> Self {
        let mut next = self.clone();
        next.ids.push(id);
        next
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Retry {
    None,
    SafeRead,
    SafeRepeatPost,
    IdempotentKeyedPost,
}
#[derive(Clone, Copy)]
pub(crate) enum Match {
    None,
    Required,
    Optional,
}
pub(crate) struct Operation {
    pub name: &'static str,
    pub method: Method,
    pub path: &'static str,
    pub statuses: &'static [u16],
    pub retry: Retry,
    pub if_match: Match,
    pub retry_after: bool,
    pub workspace: bool,
    pub required: &'static [&'static str],
}

enum Body {
    Empty,
    Json(Bytes),
    Binary(reqwest::Body),
    Multipart(UploadFile),
    EncodedMultipart { content_type: String, bytes: Bytes },
    Invalid,
}

type JsonReceiver<'a> = dyn FnMut(Response<Option<Bytes>>) -> Result<(), Error> + Send + 'a;

enum Receiver<'a> {
    Json(&'a mut JsonReceiver<'a>),
    Binary(&'a mut Option<BinaryResponse>),
}
impl Receiver<'_> {
    async fn receive(
        &mut self,
        client: &Client,
        request: RequestBuilder,
        statuses: &[u16],
    ) -> Result<StatusCode, Error> {
        match self {
            Self::Json(decode) => {
                let response = client.json_bytes(request, statuses).await?;
                let status = response.status;
                decode(response)?;
                Ok(status)
            }
            Self::Binary(output) => {
                let response = client.send(request, statuses).await?;
                let status = response.status;
                **output = Some(response);
                Ok(status)
            }
        }
    }
}

pub(crate) struct Request {
    client: Client,
    operation: Operation,
    ids: Vec<String>,
    // Preserve query order independently of serde_json object ordering.
    params: Vec<(&'static str, Value)>,
    headers: BTreeMap<&'static str, String>,
    body: Body,
    device_credential: Option<(&'static str, crate::Secret)>,
    invalid: bool,
    pub timeout: Option<Duration>,
}
impl Request {
    pub fn client(&self) -> &Client {
        &self.client
    }
    pub fn id(&self, index: usize) -> &str {
        &self.ids[index]
    }
    pub fn new(client: Client, ids: Vec<String>, operation: Operation) -> Self {
        Self {
            client,
            operation,
            ids,
            params: Vec::new(),
            headers: BTreeMap::new(),
            body: Body::Empty,
            device_credential: None,
            invalid: false,
            timeout: None,
        }
    }
    fn param(&self, name: &str) -> Option<&Value> {
        self.params
            .iter()
            .find_map(|(key, value)| (*key == name).then_some(value))
    }
    pub fn query(&mut self, key: &'static str, value: impl Serialize) {
        match serde_json::to_value(value) {
            Ok(value) => {
                if let Some((_, previous)) = self.params.iter_mut().find(|(name, _)| *name == key) {
                    *previous = value;
                } else {
                    self.params.push((key, value));
                }
            }
            Err(_) => self.invalid = true,
        }
    }
    pub fn with_query(mut self, key: &'static str, value: impl Serialize) -> Self {
        self.query(key, value);
        self
    }
    pub fn header(&mut self, key: &'static str, value: impl ToString) {
        self.headers.insert(key, value.to_string());
    }
    pub fn json(mut self, body: &impl Serialize) -> Self {
        self.body = serde_json::to_vec(body).map_or(Body::Invalid, |v| Body::Json(v.into()));
        self
    }
    pub fn device_credential(mut self, header: &'static str, credential: crate::Secret) -> Self {
        self.device_credential = Some((header, credential));
        self
    }
    pub fn multipart(mut self, file: UploadFile) -> Self {
        self.body = Body::Multipart(file);
        self
    }
    pub fn binary(mut self, body: reqwest::Body) -> Self {
        self.body = Body::Binary(body);
        self
    }
    fn deadline(&self) -> Option<Instant> {
        self.timeout
            .and_then(|timeout| Instant::now().checked_add(timeout))
    }
    fn build(&mut self, client: &Client) -> Result<RequestBuilder, Error> {
        if self.invalid || matches!(self.body, Body::Invalid) {
            return Err(Error::InvalidInput);
        }
        if matches!(self.operation.if_match, Match::Required)
            && self.headers.get("If-Match").is_none_or(String::is_empty)
        {
            return Err(Error::MissingParameter("If-Match"));
        }
        for &name in self.operation.required {
            if self.param(name).is_none() && self.headers.get(name).is_none_or(String::is_empty) {
                return Err(Error::MissingParameter(name));
            }
        }
        let mut request = client.request(
            self.operation.method.clone(),
            self.operation.path,
            &self.ids,
        )?;
        if self.operation.workspace {
            request = client.scoped_request(request, None)?;
        }
        if let Some((header, credential)) = &self.device_credential {
            request = client.device_request(request, header, credential)?;
        }
        for (key, value) in &self.headers {
            request = request.header(*key, value);
        }
        for (key, value) in &self.params {
            request = query(request, key, value)?;
        }
        Ok(match &self.body {
            Body::Empty => request,
            Body::Json(body) => request
                .header("Content-Type", "application/json")
                .body(body.clone()),
            Body::EncodedMultipart {
                content_type,
                bytes,
            } => request
                .header("Content-Type", content_type)
                .body(bytes.clone()),
            _ => match std::mem::replace(&mut self.body, Body::Empty) {
                Body::Binary(body) => request.body(body),
                Body::Multipart(file) => request.multipart(file.form()?),
                _ => return Err(Error::InvalidInput),
            },
        })
    }
    fn key(&mut self) -> Result<Option<String>, Error> {
        if !matches!(self.operation.retry, Retry::IdempotentKeyedPost) {
            return Ok(None);
        }
        let key = crate::workflow::request_key(self.headers.get("Idempotency-Key").cloned())?;
        self.headers.insert("Idempotency-Key", key.clone());
        Ok(Some(key))
    }
    fn retries(&self, key: Option<&str>) -> u32 {
        let replayable = matches!(
            &self.body,
            Body::Empty | Body::Json(_) | Body::EncodedMultipart { .. }
        );
        if self.headers.contains_key("If-Match") || !replayable {
            return 0;
        }
        let safe = match self.operation.retry {
            Retry::None => false,
            Retry::SafeRead | Retry::SafeRepeatPost => true,
            Retry::IdempotentKeyedPost => key.is_some(),
        };
        if safe { self.client.max_retries() } else { 0 }
    }
    async fn dispatch(mut self, mut receiver: Receiver<'_>) -> Result<(), Error> {
        let client = self.client.clone();
        let key = self.key()?;
        let deadline = self.deadline();
        if self.client.max_retries() != 0
            && matches!(&self.body, Body::Multipart(file) if file.body.as_bytes().is_some())
            && let Body::Multipart(file) = std::mem::replace(&mut self.body, Body::Empty)
        {
            // Encode once so every retry reuses the exact multipart boundary and bytes.
            let form = file.form()?;
            let content_type = format!("multipart/form-data; boundary={}", form.boundary());
            let bytes = form
                .into_stream()
                .try_fold(BytesMut::new(), |mut body, chunk| async move {
                    body.extend_from_slice(&chunk);
                    Ok(body)
                })
                .await
                .map_err(|_| Error::InvalidInput)?
                .freeze();
            self.body = Body::EncodedMultipart {
                content_type,
                bytes,
            };
        }
        let retries = self.retries(key.as_deref());
        let operation = self.operation.name;
        let mut work = async |transport: &Client| {
            for attempt in 0..=retries {
                let request = self.build(transport)?;
                // Decode and validate before leaving the tracked mutation, so a bad
                // acknowledgement retains the attempted status and idempotency key.
                let result = receiver
                    .receive(transport, request, self.operation.statuses)
                    .await;
                tracing::debug!(
                    operation = self.operation.name,
                    attempt,
                    status = result
                        .as_ref()
                        .map(StatusCode::as_u16)
                        .unwrap_or_else(|e| e.status().unwrap_or(0)),
                    "Service request"
                );
                let Some(delay) = result
                    .as_ref()
                    .err()
                    .and_then(|err| retry_delay(err, attempt, self.operation.retry_after))
                else {
                    return result.map(|_| ());
                };
                if attempt == retries
                    || deadline
                        .is_some_and(|end| end.saturating_duration_since(Instant::now()) <= delay)
                {
                    return result.map(|_| ());
                }
                tokio::time::sleep(delay).await;
            }
            unreachable!("request attempts always return")
        };
        if let Some(key) = key {
            client.mutation(operation, key, deadline, work).await
        } else if let Some(deadline) = deadline {
            tokio::time::timeout_at(deadline, work(&client))
                .await
                .unwrap_or(Err(Error::Timeout))
        } else {
            work(&client).await
        }
    }
    pub async fn send_json<T: DeserializeOwned + Default + Send + 'static>(
        self,
    ) -> Result<RawResponse<T>, Error> {
        self.send_json_checked(|_| true).await
    }
    pub async fn send_json_checked<T: DeserializeOwned + Default + Send + 'static>(
        self,
        valid: impl Fn(&T) -> bool + Send + Sync + 'static,
    ) -> Result<RawResponse<T>, Error> {
        let mut output = None;
        self.dispatch(Receiver::Json(&mut |response| {
            let response = response.decode_json()?;
            if !valid(&response.data) {
                return Err(ProtocolError::response(
                    ProtocolKind::InvalidReceipt,
                    response.status.as_u16(),
                    &response.headers,
                ));
            }
            output = Some(RawResponse::new(
                response.status,
                response.headers,
                response.data,
            ));
            Ok(())
        }))
        .await?;
        Ok(output.expect("successful JSON dispatch decoded a response"))
    }
    pub async fn send_binary(self) -> Result<RawResponse<BinaryResponse>, Error> {
        let mut output = None;
        self.dispatch(Receiver::Binary(&mut output)).await?;
        let response = output.expect("successful binary dispatch received a response");
        Ok(RawResponse::new(
            response.status,
            response.headers.clone(),
            response,
        ))
    }
}

fn retry_delay(error: &Error, attempt: u32, documented_retry_after: bool) -> Option<Duration> {
    match error {
        Error::Api(e) if matches!(e.status, 408 | 429 | 500..=599) => {
            if let Some(value) = &e.retry_after {
                let delay = value
                    .parse::<u64>()
                    .map(Duration::from_secs)
                    .ok()
                    .or_else(|| {
                        chrono::DateTime::parse_from_rfc2822(value)
                            .ok()
                            .map(|date| {
                                (date.with_timezone(&chrono::Utc) - chrono::Utc::now())
                                    .to_std()
                                    .unwrap_or_default()
                            })
                    });
                if let Some(delay) = delay {
                    // Decline long waits rather than retrying before the server allows it.
                    return (delay <= Duration::from_secs(60)).then_some(delay);
                }
            }
            if e.status == 429 && documented_retry_after {
                // A documented throttle says when to retry. Do not invent a delay.
                return None;
            }
        }
        Error::Connection(e) if !matches!(e.stage, crate::TransportStage::Build) => {}
        _ => return None,
    }
    Some(Duration::from_millis(100 * 2u64.pow(attempt.min(8))))
}

pub(crate) fn paginate<T, P>(
    request: Request,
    items: fn(P) -> Vec<T>,
    cursor: fn(&P) -> Option<String>,
) -> impl Stream<Item = Result<T, Error>> + Send + 'static
where
    T: Send + 'static,
    P: DeserializeOwned + Default + Send + 'static,
{
    paginate_pages(request, cursor)
        .map_ok(move |page| stream::iter(items(page).into_iter().map(Ok)))
        .try_flatten()
}

pub(crate) fn paginate_pages<P>(
    mut request: Request,
    cursor: fn(&P) -> Option<String>,
) -> impl Stream<Item = Result<P, Error>> + Send + 'static
where
    P: DeserializeOwned + Default + Send + 'static,
{
    let mut seen = HashSet::new();
    if let Some(first) = request.param("cursor").and_then(Value::as_str) {
        seen.insert(first.to_owned());
    }
    if request.operation.name == "get_model_catalog" && request.param("limit").is_none() {
        request.query("limit", 100);
    }
    stream::try_unfold(
        (Some(request), seen),
        move |(request, mut seen)| async move {
            let Some(mut next) = request else {
                return Ok(None);
            };
            let response: RawResponse<P> = next.for_page().send_json().await?;
            let request = if let Some(cursor) = cursor(&response.value) {
                if !seen.insert(cursor.clone()) {
                    return Err(ProtocolError::response(
                        ProtocolKind::RepeatedCursor,
                        response.status.as_u16(),
                        &response.headers,
                    ));
                }
                next.query("cursor", cursor);
                next.params.retain(|(key, _)| *key != "anchor");
                Some(next)
            } else {
                None
            };
            Ok(Some((response.value, (request, seen))))
        },
    )
}
impl Request {
    fn for_page(&self) -> Self {
        Self {
            client: self.client.clone(),
            ids: self.ids.clone(),
            params: self.params.clone(),
            headers: self.headers.clone(),
            device_credential: self.device_credential.clone(),
            invalid: self.invalid,
            timeout: self.timeout,
            operation: Operation {
                method: self.operation.method.clone(),
                ..self.operation
            },
            body: Body::Empty,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documented_throttle_only_retries_when_the_server_supplies_a_valid_delay() {
        let error = |header: Option<&str>| {
            Error::Api(Box::new(crate::ApiError {
                status: 429,
                code: "rate_limited".into(),
                message: String::new(),
                details: Value::Null,
                reason: None,
                request_id: None,
                retry_after: header.map(str::to_owned),
                headers: Default::default(),
            }))
        };
        assert_eq!(retry_delay(&error(None), 0, true), None);
        assert_eq!(retry_delay(&error(Some("invalid")), 0, true), None);
        assert_eq!(
            retry_delay(&error(Some("0")), 0, true),
            Some(Duration::ZERO)
        );
        assert_eq!(
            retry_delay(&error(None), 0, false),
            Some(Duration::from_millis(100))
        );
    }

    #[test]
    fn retry_after_waits_longer_than_the_budget_are_not_retried_early() {
        let error = |value: String| {
            Error::Api(Box::new(crate::ApiError {
                status: 429,
                code: "rate_limited".into(),
                message: String::new(),
                details: Value::Null,
                reason: None,
                request_id: None,
                retry_after: Some(value),
                headers: Default::default(),
            }))
        };
        let future = (chrono::Utc::now() + chrono::TimeDelta::minutes(5)).to_rfc2822();
        assert_eq!(retry_delay(&error(future), 0, true), None);
        assert_eq!(retry_delay(&error("61".into()), 0, true), None);
        assert_eq!(
            retry_delay(&error("60".into()), 0, true),
            Some(Duration::from_secs(60))
        );
    }
}
