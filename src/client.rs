use crate::{ProtocolError, ProtocolKind, TransportError, TransportStage};
use bytes::Bytes;
use reqwest::{Method, Url, header};
use serde::{Serialize, Serializer, de::DeserializeOwned};
use serde_json::Value;
use std::{
    fmt,
    future::Future,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU16, Ordering},
    },
};
use tokio_util::sync::CancellationToken;

/// A decoded HTTP response used by the shared transport and raw wire bindings.
#[derive(Debug, Clone)]
pub struct Response<T> {
    pub data: T,
    pub status: reqwest::StatusCode,
    pub headers: header::HeaderMap,
}

impl Response<Option<Bytes>> {
    pub(crate) fn decode_json<T: DeserializeOwned + Default>(self) -> Result<Response<T>, Error> {
        let data = match self.data {
            None => T::default(),
            Some(raw) => serde_json::from_slice(&raw).map_err(|_| {
                ProtocolError::response(
                    ProtocolKind::InvalidJson,
                    self.status.as_u16(),
                    &self.headers,
                )
            })?,
        };
        Ok(Response {
            data,
            status: self.status,
            headers: self.headers,
        })
    }
}

/// Credentials serialize only through the authenticated transport.
#[derive(Clone, Default)]
pub struct Secret(String);
impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }
    pub(crate) fn device_header(&self) -> Result<header::HeaderValue, Error> {
        if self.0.is_empty() {
            return Err(Error::MissingParameter("device_credential"));
        }
        self.bearer_header()
    }
    fn bearer_header(&self) -> Result<header::HeaderValue, Error> {
        sensitive_header(&format!("Bearer {}", self.0))
    }
}
impl From<String> for Secret {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}
impl From<&str> for Secret {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}
impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret([REDACTED])")
    }
}
impl fmt::Display for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}
impl Serialize for Secret {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.0)
    }
}

pub struct ApiError {
    pub status: u16,
    pub code: String,
    pub message: String,
    pub details: Value,
    pub reason: Option<String>,
    pub request_id: Option<String>,
    pub retry_after: Option<String>,
    pub headers: header::HeaderMap,
}
impl ApiError {
    /// Reset time from a Service periodic-budget admission conflict.
    pub fn budget_resets_at(&self) -> Option<&str> {
        if self.status != 409
            || self.details["kind"] != "budget"
            || self.reason.as_deref() != Some("budget_exceeded")
        {
            return None;
        }
        let timestamp = self.details["resets_at"].as_str()?;
        chrono::DateTime::parse_from_rfc3339(timestamp).ok()?;
        Some(timestamp)
    }
    /// Structured validation issues, with malformed entries ignored. The full
    /// Service payload remains available in `details`.
    pub fn field_issues(&self) -> impl Iterator<Item = (&str, &str)> {
        self.details["fields"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|issue| {
                Some((
                    issue.get("field")?.as_str()?,
                    issue.get("reason")?.as_str()?,
                ))
            })
    }
}
impl fmt::Debug for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ApiError")
            .field("status", &self.status)
            .field("code", &self.code)
            .field("request_id", &self.request_id)
            .finish_non_exhaustive()
    }
}
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    Api(Box<ApiError>),
    UnknownOutcome {
        operation: &'static str,
        idempotency_key: String,
        http_status: Option<u16>,
        cause: Box<Error>,
    },
    PreviewInterrupted(crate::PreviewInterruptedError),
    Connection(TransportError),
    UnexpectedResponse(ProtocolError),
    Timeout,
    MutationTimeout,
    InvalidInput,
    MissingParameter(&'static str),
    MissingEnvironment(&'static str),
    WorkspaceRequiresLogin,
    DeviceCredentialRequiresPublicClient,
    InvalidCa,
    File(std::io::Error),
    #[cfg(feature = "realtime")]
    RealtimeConnection,
    InboxEntry {
        entry: Box<crate::generated::models::EntryView>,
        run: Option<Box<crate::generated::models::RunView>>,
    },
    Closed,
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownOutcome {
                operation,
                idempotency_key,
                cause,
                ..
            } => write!(
                f,
                "{operation} outcome unknown (key {idempotency_key}); check Service state or replay the same intent: {cause}"
            ),
            Self::PreviewInterrupted(e) => e.fmt(f),
            Self::Api(e) => {
                write!(f, "{}: {} (HTTP {})", e.code, e.message, e.status)?;
                if let Some(request_id) = &e.request_id {
                    write!(f, "; request_id={request_id}")?;
                }
                if e.status == 412
                    && let Some(etag) = e.details["current_etag"].as_str()
                {
                    write!(f, "; current_etag={etag}")?;
                }
                Ok(())
            }
            Self::Connection(error) => error.fmt(f),
            Self::UnexpectedResponse(error) => error.fmt(f),
            Self::MutationTimeout => {
                f.write_str("Mutation request deadline elapsed; inspect dispatch evidence")
            }
            Self::Timeout => {
                f.write_str("Local observation deadline elapsed; remote work may continue")
            }
            Self::InvalidInput => f.write_str(
                "Invalid Service URL, resource identifier, content type, or precondition",
            ),
            Self::MissingParameter(name) => write!(f, "Set the required {name} request parameter"),
            Self::MissingEnvironment(name) => {
                write!(f, "Set {name} before constructing an environment client")
            }
            Self::WorkspaceRequiresLogin => f.write_str(
                "Workspace selection requires a login session; an API key already has a workspace",
            ),
            Self::DeviceCredentialRequiresPublicClient => f.write_str(
                "Device authentication requires a client without session or API-key credentials",
            ),
            Self::InboxEntry { entry, .. } => {
                if let Some(run_id) = entry.blocked_by_run_id.as_ref().and_then(Option::as_ref) {
                    write!(
                        f,
                        "Inbox entry {} is blocked by Run {run_id}; resolve the Run before waiting again",
                        entry.id
                    )
                } else {
                    write!(
                        f,
                        "Inbox entry {} settled as {} without incorporation",
                        entry.id, entry.status
                    )
                }
            }
            #[cfg(feature = "realtime")]
            Self::RealtimeConnection => {
                f.write_str("Realtime WebSocket failed; read the Run to recover its outcome")
            }
            Self::File(error) => write!(f, "Could not read upload file: {error}"),
            Self::InvalidCa => f.write_str("Could not load a valid PEM CA bundle"),
            Self::Closed => f.write_str("Client is closed"),
        }
    }
}
impl Error {
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Api(error) => Some(error.status),
            Self::UnexpectedResponse(error) => error.status,
            Self::UnknownOutcome { http_status, .. } => *http_status,
            _ => None,
        }
    }
}
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::UnknownOutcome { cause, .. } => Some(cause.as_ref()),
            Self::PreviewInterrupted(error) => Some(error),
            Self::Connection(error) => Some(error),
            Self::UnexpectedResponse(error) => Some(error),
            _ => None,
        }
    }
}
#[cfg(feature = "raw")]
#[derive(Debug)]
pub enum CallError<E> {
    Closed,
    InvalidInput,
    Operation(E),
}
#[cfg(feature = "raw")]
impl<E: fmt::Display> fmt::Display for CallError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Closed => f.write_str("Client is closed"),
            Self::InvalidInput => f.write_str("Invalid session CSRF token"),
            Self::Operation(e) => e.fmt(f),
        }
    }
}
#[cfg(feature = "raw")]
impl<E: std::error::Error + 'static> std::error::Error for CallError<E> {}

type CsrfSource = Arc<dyn Fn() -> Option<String> + Send + Sync>;

/// Cheap clone over one transport, authentication and local cancellation lifetime.
/// Explicit close on any clone closes all handles; dropping one clone does not.
#[derive(Clone)]
pub struct Client {
    inner: Arc<ClientInner>,
    // Private per-mutation provenance, never a global counter or retry policy.
    dispatch: Option<Arc<MutationDispatch>>,
    workspace: Option<header::HeaderValue>,
    bearer: Option<header::HeaderValue>,
}
#[derive(Default)]
struct MutationDispatch {
    attempted: AtomicBool,
    previous_ambiguous: AtomicBool,
    status: AtomicU16,
}
struct ClientInner {
    base_url: Url,
    http: Mutex<Option<reqwest::Client>>,
    shutdown: CancellationToken,
    csrf: Option<CsrfSource>,
    response_limit: usize,
    max_retries: u32,
    #[cfg(feature = "realtime")]
    ca_bundles: Vec<Vec<u8>>,
}

pub struct ClientBuilder {
    base_url: String,
    token: Secret,
    workspace: Option<String>,
    http: reqwest::ClientBuilder,
    csrf: Option<CsrfSource>,
    session: Option<Arc<reqwest::cookie::Jar>>,
    response_limit: usize,
    max_retries: u32,
    #[cfg(feature = "realtime")]
    ca_bundles: Vec<Vec<u8>>,
}
impl ClientBuilder {
    pub fn bearer(mut self, token: Secret) -> Self {
        self.token = token;
        self
    }
    /// Select the workspace of a login session for workspace-scoped requests.
    /// API keys already carry their workspace; leave this unset for API keys.
    pub fn workspace(mut self, id: impl Into<String>) -> Self {
        self.workspace = Some(id.into());
        self
    }
    /// Customize TLS and connection settings before SDK redirect/retry policy.
    pub fn http_builder(mut self, http: reqwest::ClientBuilder) -> Self {
        self.http = http;
        self
    }
    /// Set the connection timeout on the current HTTP builder.
    pub fn connect_timeout(mut self, timeout: std::time::Duration) -> Self {
        self.http = self.http.connect_timeout(timeout);
        self
    }
    /// Set the transport timeout, including response body reads.
    pub fn timeout(mut self, timeout: std::time::Duration) -> Self {
        self.http = self.http.timeout(timeout);
        self
    }
    /// Add an explicit proxy. The default builder does not use ambient proxies.
    pub fn proxy(mut self, proxy: reqwest::Proxy) -> Self {
        self.http = self.http.proxy(proxy);
        self
    }
    /// The caller updates the CSRF token after login; the callback may run concurrently.
    pub fn session(
        mut self,
        jar: Arc<reqwest::cookie::Jar>,
        csrf: impl Fn() -> Option<String> + Send + Sync + 'static,
    ) -> Self {
        self.csrf = Some(Arc::new(csrf));
        self.session = Some(jar);
        self
    }
    pub fn response_limit(mut self, bytes: usize) -> Self {
        self.response_limit = bytes;
        self
    }
    /// Set the number of retries on operations the Service declares safe to replay.
    pub fn max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }
    /// Disable automatic retries on safe or idempotency-keyed operations.
    pub fn no_retries(self) -> Self {
        self.max_retries(0)
    }
    /// Trust an additional PEM CA bundle without disabling certificate validation.
    pub fn ca_bundle(mut self, pem: &[u8]) -> Result<Self, Error> {
        let certs = reqwest::Certificate::from_pem_bundle(pem).map_err(|_| Error::InvalidCa)?;
        if certs.is_empty() {
            return Err(Error::InvalidCa);
        }
        #[cfg(feature = "realtime")]
        self.ca_bundles.push(pem.to_vec());
        for cert in certs {
            self.http = self.http.add_root_certificate(cert);
        }
        Ok(self)
    }
    /// Establish a cookie session on this transport and share its CSRF state across clones.
    pub async fn login_session(
        self,
        email: impl Into<String>,
        password: impl Into<String>,
    ) -> Result<Client, Error> {
        let csrf = Arc::new(Mutex::new(None::<String>));
        let read_token = csrf.clone();
        let jar = Arc::new(reqwest::cookie::Jar::default());
        let client = self
            .session(jar, move || {
                read_token.lock().unwrap_or_else(|e| e.into_inner()).clone()
            })
            .build()?;
        let input = crate::generated::models::LoginInput::new(email.into(), password.into());
        let request = client
            .request(Method::POST, "/api/v1/auth/login", &[])?
            .json(&input);
        let login: Response<crate::generated::models::LoginOutput> =
            client.json(request, &[200]).await?;
        *csrf.lock().unwrap_or_else(|e| e.into_inner()) = Some(login.data.csrf_token);
        Ok(client)
    }
    pub fn build(self) -> Result<Client, Error> {
        let workspace = workspace_header(self.session.is_some(), None, self.workspace.as_deref())?;
        let base_url = Url::parse(&self.base_url).map_err(|_| Error::InvalidInput)?;
        if !matches!(base_url.scheme(), "http" | "https")
            || base_url.host_str().is_none()
            || !base_url.username().is_empty()
            || base_url.password().is_some()
            || base_url.query().is_some()
            || base_url.fragment().is_some()
            || self.response_limit == 0
            || (self.session.is_some() && !self.token.0.is_empty())
        {
            return Err(Error::InvalidInput);
        }
        let bearer = (!self.token.0.is_empty())
            .then(|| self.token.bearer_header())
            .transpose()?;
        let http = match self.session {
            Some(jar) => self.http.cookie_provider(jar),
            None => self.http,
        };
        let http = http
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .build()
            .map_err(|error| TransportError::classify(error, TransportStage::Build))?;
        Ok(Client {
            inner: Arc::new(ClientInner {
                base_url,
                http: Mutex::new(Some(http)),
                shutdown: CancellationToken::new(),
                csrf: self.csrf,
                response_limit: self.response_limit,
                max_retries: self.max_retries,
                #[cfg(feature = "realtime")]
                ca_bundles: self.ca_bundles,
            }),
            dispatch: None,
            workspace,
            bearer,
        })
    }
}
impl Client {
    pub fn builder(base_url: impl Into<String>) -> ClientBuilder {
        ClientBuilder {
            base_url: base_url.into(),
            token: Secret::default(),
            workspace: None,
            http: reqwest::Client::builder().no_proxy(),
            csrf: None,
            session: None,
            response_limit: 16 << 20,
            max_retries: 2,
            #[cfg(feature = "realtime")]
            ca_bundles: Vec::new(),
        }
    }
    /// Authenticate with a key for an explicit URL. No environment fallback is used.
    pub fn new(base_url: impl Into<String>, key: impl Into<Secret>) -> Result<Self, Error> {
        let key = key.into();
        if key.0.is_empty() {
            return Err(Error::MissingParameter("API key"));
        }
        Self::builder(base_url).bearer(key).build()
    }
    /// Authenticate with `A13N_SERVICE_URL` and `A13N_API_KEY`.
    pub fn from_env() -> Result<Self, Error> {
        fn required(name: &'static str) -> Result<String, Error> {
            std::env::var(name)
                .ok()
                .filter(|s| !s.is_empty())
                .ok_or(Error::MissingEnvironment(name))
        }
        let mut builder = Self::builder(required("A13N_SERVICE_URL")?)
            .bearer(Secret::new(required("A13N_API_KEY")?));
        if let Some(path) = std::env::var_os("A13N_CA_BUNDLE") {
            builder = builder.ca_bundle(&std::fs::read(path).map_err(|_| Error::InvalidCa)?)?;
        }
        builder.build()
    }
    /// Select a different API key while sharing the transport and shutdown lifetime.
    /// Cookie-session clients cannot switch to bearer authentication.
    pub fn with_bearer(&self, key: impl Into<Secret>) -> Result<Self, Error> {
        if self.inner.csrf.is_some() {
            return Err(Error::InvalidInput);
        }
        let key = key.into();
        if key.0.is_empty() {
            return Err(Error::MissingParameter("API key"));
        }
        let mut client = self.clone();
        client.bearer = Some(key.bearer_header()?);
        client.workspace = None;
        Ok(client)
    }
    /// Connect without credentials.
    pub fn public(base_url: impl Into<String>) -> Result<Self, Error> {
        Self::builder(base_url).build()
    }
    pub async fn login_session(
        base_url: impl Into<String>,
        email: impl Into<String>,
        password: impl Into<String>,
    ) -> Result<Self, Error> {
        Self::builder(base_url).login_session(email, password).await
    }
    /// Derive a scoped login client that shares the transport, cookies and CSRF token.
    pub fn with_workspace(&self, id: impl AsRef<str>) -> Result<Self, Error> {
        let mut client = self.clone();
        client.workspace = workspace_header(self.inner.csrf.is_some(), None, Some(id.as_ref()))?;
        Ok(client)
    }
    #[cfg(feature = "realtime")]
    pub(crate) fn base_url(&self) -> &Url {
        &self.inner.base_url
    }
    #[cfg(feature = "realtime")]
    pub(crate) fn ca_bundles(&self) -> &[Vec<u8>] {
        &self.inner.ca_bundles
    }
    pub(crate) fn max_retries(&self) -> u32 {
        self.inner.max_retries
    }
    #[cfg(feature = "raw")]
    pub(crate) fn raw_resources(&self) -> crate::resources::ServiceResources<'_> {
        crate::resources::ServiceResources(crate::resources::Binding {
            client: self,
            ids: Vec::new(),
        })
    }
    pub(crate) fn http(&self) -> Result<reqwest::Client, Error> {
        self.inner
            .http
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
            .ok_or(Error::Closed)
    }
    pub fn close(&self) {
        self.inner.shutdown.cancel();
        self.inner
            .http
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
    }
    pub(crate) async fn observe<T>(
        &self,
        work: impl Future<Output = Result<T, Error>>,
    ) -> Result<T, Error> {
        tokio::select! { biased; _=self.inner.shutdown.cancelled()=>Err(Error::Closed),result=work=>result }
    }
    /// Advanced generated protocol access. Consume raw bodies inside this closure
    /// when parent shutdown must cover their delivery. The generated parser is unbounded.
    #[doc(hidden)]
    #[cfg(feature = "raw")]
    pub async fn execute<T, E>(
        &self,
        operation: impl AsyncFnOnce(
            &crate::generated::apis::configuration::Configuration,
        ) -> Result<T, E>,
    ) -> Result<T, CallError<E>> {
        let http = self.http().map_err(|_| CallError::Closed)?;
        // Configuration carries the current CSRF key for generated session mutations.
        let csrf_token = self.inner.csrf.as_ref().and_then(|source| source());
        let csrf_token = csrf_token
            .as_deref()
            .map(sensitive_header)
            .transpose()
            .map_err(|_| CallError::InvalidInput)?;
        let configuration = crate::generated::apis::configuration::Configuration {
            base_path: self.inner.base_url.as_str().trim_end_matches('/').into(),
            client: http,
            user_agent: None,
            basic_auth: None,
            oauth_access_token: None,
            bearer_access_token: None,
            csrf_token,
            authorization: self.bearer.clone(),
            workspace: self.workspace.clone(),
            login_session: self.inner.csrf.is_some(),
            allow_device_auth: self.allows_device_auth(),
        };
        tokio::select! { biased; _=self.inner.shutdown.cancelled()=>Err(CallError::Closed),result=operation(&configuration)=>result.map_err(CallError::Operation) }
    }
    pub(crate) fn request(
        &self,
        method: Method,
        path: &str,
        ids: &[String],
    ) -> Result<reqwest::RequestBuilder, Error> {
        let mut url = self.inner.base_url.clone();
        let mut segments = url.path_segments_mut().map_err(|_| Error::InvalidInput)?;
        segments.pop_if_empty();
        let mut values = ids.iter();
        for segment in path.trim_start_matches('/').split('/') {
            let value = if segment.starts_with('{') {
                values.next().ok_or(Error::InvalidInput)?.as_str()
            } else {
                segment
            };
            if value.is_empty() || value == "." || value == ".." {
                return Err(Error::InvalidInput);
            }
            segments.push(value);
        }
        drop(segments);
        let mut request = self.http()?.request(method.clone(), url);
        if let Some(bearer) = &self.bearer {
            request = request.header(header::AUTHORIZATION, bearer.clone());
        }
        if !matches!(method, Method::GET | Method::HEAD | Method::OPTIONS)
            && let Some(csrf) = self.inner.csrf.as_ref().and_then(|source| source())
        {
            request = request.header("X-CSRF-Token", sensitive_header(&csrf)?);
        }
        Ok(request)
    }
    /// An explicit session-only selector replaces the client's session default.
    pub(crate) fn scoped_request(
        &self,
        request: reqwest::RequestBuilder,
        explicit: Option<&str>,
    ) -> Result<reqwest::RequestBuilder, Error> {
        Ok(
            match workspace_header(self.inner.csrf.is_some(), self.workspace.as_ref(), explicit)? {
                Some(value) => request.header("X-Workspace-ID", value),
                None => request,
            },
        )
    }
    fn allows_device_auth(&self) -> bool {
        self.inner.csrf.is_none() && self.bearer.is_none()
    }
    pub(crate) fn device_request(
        &self,
        request: reqwest::RequestBuilder,
        header: &'static str,
        credential: &Secret,
    ) -> Result<reqwest::RequestBuilder, Error> {
        if !self.allows_device_auth() {
            return Err(Error::DeviceCredentialRequiresPublicClient);
        }
        Ok(request.header(header, credential.device_header()?))
    }
    pub(crate) async fn send(
        &self,
        request: reqwest::RequestBuilder,
        statuses: &[u16],
    ) -> Result<BinaryResponse, Error> {
        self.observe(async {
            let request = request
                .build()
                .map_err(|error| TransportError::classify(error, TransportStage::Build))?;
            let http = self.http()?;
            if let Some(dispatch) = &self.dispatch {
                if dispatch.attempted.swap(true, Ordering::SeqCst) {
                    dispatch.previous_ambiguous.store(true, Ordering::SeqCst);
                }
                dispatch.status.store(0, Ordering::SeqCst);
            }
            let mut response = http
                .execute(request)
                .await
                .map_err(|error| TransportError::classify(error, TransportStage::Request))?;
            if let Some(dispatch) = &self.dispatch {
                dispatch
                    .status
                    .store(response.status().as_u16(), Ordering::SeqCst);
            }
            if !statuses.contains(&response.status().as_u16()) {
                let status = response.status().as_u16();
                let headers = response.headers().clone();
                let value: Value = read_bounded(&mut response, self.inner.response_limit)
                    .await
                    .ok()
                    .and_then(|raw| serde_json::from_slice(&raw).ok())
                    .unwrap_or(Value::Null);
                let e = &value["error"];
                // Only a canonical Service rejection acknowledges a mutation's failure.
                // A gateway status/HTML page cannot prove that the intent was rejected.
                if let Some(dispatch) = &self.dispatch
                    && status < 500
                    && e["code"].as_str().is_some_and(|code| !code.is_empty())
                    && e["message"].is_string()
                    && e["details"].is_object()
                    && e.get("request_id")
                        .is_some_and(|value| value.is_null() || value.is_string())
                {
                    dispatch.attempted.store(false, Ordering::SeqCst);
                }
                return Err(Error::Api(Box::new(ApiError {
                    status,
                    code: e["code"].as_str().unwrap_or("http_error").into(),
                    message: e["message"]
                        .as_str()
                        .unwrap_or("Service request failed")
                        .into(),
                    details: e["details"].clone(),
                    reason: e["details"]["reason"].as_str().map(str::to_owned),
                    request_id: e["request_id"]
                        .as_str()
                        .map(str::to_owned)
                        .or_else(|| text_header(&headers, "x-request-id").map(str::to_owned)),
                    retry_after: text_header(&headers, "retry-after").map(str::to_owned),
                    headers,
                })));
            }
            Ok(BinaryResponse {
                status: response.status(),
                headers: response.headers().clone(),
                response: Some(response),
                shutdown: self.inner.shutdown.clone(),
            })
        })
        .await
    }
    pub(crate) async fn json<T: DeserializeOwned + Default>(
        &self,
        request: reqwest::RequestBuilder,
        statuses: &[u16],
    ) -> Result<Response<T>, Error> {
        self.json_bytes(request, statuses).await?.decode_json()
    }
    pub(crate) async fn json_bytes(
        &self,
        request: reqwest::RequestBuilder,
        statuses: &[u16],
    ) -> Result<Response<Option<Bytes>>, Error> {
        self.observe(async {
            let mut response = self.send(request, statuses).await?;
            let data = if matches!(response.status.as_u16(), 204 | 303) {
                None
            } else {
                let raw = read_bounded(
                    response.response.as_mut().ok_or(Error::Closed)?,
                    self.inner.response_limit,
                )
                .await?;
                Some(raw.into())
            };
            Ok(Response {
                data,
                status: response.status,
                headers: response.headers,
            })
        })
        .await
    }
    pub(crate) fn shutdown(&self) -> &CancellationToken {
        &self.inner.shutdown
    }
    pub(crate) async fn mutation<T>(
        &self,
        operation: &'static str,
        key: String,
        deadline: Option<tokio::time::Instant>,
        work: impl AsyncFnOnce(&Client) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let dispatch = Arc::new(MutationDispatch::default());
        let tracked = Client {
            inner: self.inner.clone(),
            dispatch: Some(dispatch.clone()),
            workspace: self.workspace.clone(),
            bearer: self.bearer.clone(),
        };
        // An already expired absolute caller deadline cannot dispatch a mutation.
        if deadline.is_some_and(|d| d <= tokio::time::Instant::now()) {
            return Err(Error::MutationTimeout);
        }
        let result = match deadline {
            Some(deadline) => tokio::time::timeout_at(deadline, work(&tracked))
                .await
                .unwrap_or(Err(Error::MutationTimeout)),
            None => work(&tracked).await,
        };
        match result {
            Err(cause)
                if dispatch.attempted.load(Ordering::SeqCst)
                    || dispatch.previous_ambiguous.load(Ordering::SeqCst) =>
            {
                Err(Error::UnknownOutcome {
                    operation,
                    idempotency_key: key,
                    http_status: match dispatch.status.load(Ordering::SeqCst) {
                        0 => None,
                        status => Some(status),
                    },
                    cause: Box::new(cause),
                })
            }
            result => result,
        }
    }
}
impl Drop for ClientInner {
    fn drop(&mut self) {
        self.shutdown.cancel();
        self.http
            .get_mut()
            .unwrap_or_else(|e| e.into_inner())
            .take();
    }
}

fn sensitive_header(value: &str) -> Result<header::HeaderValue, Error> {
    let mut value = header::HeaderValue::from_str(value).map_err(|_| Error::InvalidInput)?;
    value.set_sensitive(true);
    Ok(value)
}

pub(crate) fn workspace_header(
    login_session: bool,
    default: Option<&header::HeaderValue>,
    explicit: Option<&str>,
) -> Result<Option<header::HeaderValue>, Error> {
    let Some(value) = explicit else {
        return Ok(default.cloned());
    };
    if !login_session {
        return Err(Error::WorkspaceRequiresLogin);
    }
    if value.is_empty() {
        return Err(Error::MissingParameter("workspace"));
    }
    header::HeaderValue::from_str(value)
        .map(Some)
        .map_err(|_| Error::InvalidInput)
}

pub(crate) fn text_header<'a>(headers: &'a header::HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|v| v.to_str().ok())
}
#[cfg(feature = "raw")]
impl<T> Response<T> {
    pub fn etag(&self) -> Option<&str> {
        text_header(&self.headers, "etag")
    }
    pub fn request_id(&self) -> Option<&str> {
        text_header(&self.headers, "x-request-id")
    }
}
async fn read_bounded(response: &mut reqwest::Response, limit: usize) -> Result<Vec<u8>, Error> {
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| TransportError::classify(error, TransportStage::Body))?
    {
        if chunk.len() > limit.saturating_sub(bytes.len()) {
            return Err(ProtocolError::response(
                ProtocolKind::ResponseTooLarge,
                response.status().as_u16(),
                response.headers(),
            ));
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

/// Streaming body. Drop or close releases it; chunk reads share parent shutdown.
pub struct BinaryResponse {
    pub status: reqwest::StatusCode,
    pub headers: header::HeaderMap,
    response: Option<reqwest::Response>,
    shutdown: CancellationToken,
}
impl BinaryResponse {
    pub async fn chunk(&mut self) -> Result<Option<bytes::Bytes>, Error> {
        if self.shutdown.is_cancelled() {
            self.close();
            return Err(Error::Closed);
        }
        let Some(response) = self.response.as_mut() else {
            return Ok(None);
        };
        let result = tokio::select! {biased; _=self.shutdown.cancelled()=>Err(Error::Closed),chunk=response.chunk()=>chunk.map_err(|error|TransportError::classify(error, TransportStage::Body))};
        if !matches!(&result, Ok(Some(_))) {
            self.close()
        }
        result
    }
    pub fn close(&mut self) {
        self.response.take();
    }
}

/// An owned streaming request body; dropping its request releases this body.
pub struct UploadFile {
    pub name: String,
    pub content_type: String,
    pub body: reqwest::Body,
}
impl UploadFile {
    pub(crate) fn form(self) -> Result<reqwest::multipart::Form, Error> {
        if self.name.is_empty() || self.content_type.is_empty() {
            return Err(Error::InvalidInput);
        }
        let part = reqwest::multipart::Part::stream(self.body)
            .file_name(self.name)
            .mime_str(&self.content_type)
            .map_err(|_| Error::InvalidInput)?;
        Ok(reqwest::multipart::Form::new().part("file", part))
    }
}
