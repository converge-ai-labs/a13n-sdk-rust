//! Curated workflow values backed by the canonical wire types.
use crate::{Error, Patch, generated::models};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// Ordered multipart input. Constructors own the wire discriminators.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Input(models::MessagePayload);
impl Input {
    pub fn parts(parts: impl IntoIterator<Item = impl Into<InputPart>>) -> Self {
        Self(models::MessagePayload::new(
            parts.into_iter().map(|p| p.into().0).collect(),
        ))
    }
    pub fn from_wire(payload: models::MessagePayload) -> Self {
        Self(payload)
    }
    pub fn into_wire(self) -> models::MessagePayload {
        self.0
    }
}
impl From<models::MessagePayload> for Input {
    fn from(v: models::MessagePayload) -> Self {
        Self(v)
    }
}
impl From<&str> for Input {
    fn from(v: &str) -> Self {
        Self(text_payload(v))
    }
}
impl From<String> for Input {
    fn from(v: String) -> Self {
        Self(text_payload(v))
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub struct InputPart(models::Part);
impl InputPart {
    pub fn text(text: impl Into<String>) -> Self {
        Self(models::Part::Text(Box::new(models::TextPart::new(
            text.into(),
            models::text_part::Type::Text,
        ))))
    }
    pub fn json(value: Value) -> Self {
        Self(models::Part::Json(Box::new(models::JsonPart::new(
            models::json_part::Type::Json,
            Some(value),
        ))))
    }
    pub fn url(url: impl Into<String>) -> Self {
        Self(models::Part::Url(Box::new(models::UrlPart::new(
            models::url_part::Type::Url,
            url.into(),
        ))))
    }
    pub fn asset(id: impl Into<String>) -> Self {
        Self(models::Part::Asset(Box::new(models::AssetPart::new(
            id.into(),
            models::asset_part::Type::Asset,
        ))))
    }
    pub fn from_wire(part: models::Part) -> Self {
        Self(part)
    }
    pub fn into_wire(self) -> models::Part {
        self.0
    }
}

impl From<models::Asset> for InputPart {
    fn from(asset: models::Asset) -> Self {
        Self::asset(asset.id)
    }
}
impl From<&models::Asset> for InputPart {
    fn from(asset: &models::Asset) -> Self {
        Self::asset(&asset.id)
    }
}

/// One answer map splits to the two mandatory wire maps in one atomic request.
/// The Service, not the SDK, validates completeness against its checkpoint.
#[derive(Clone, Debug)]
pub enum Answer {
    Approve,
    Deny { reason: Patch<String> },
    Returned(Value),
    Failed(String),
}
impl Answer {
    pub fn approve() -> Self {
        Self::Approve
    }
    pub fn deny(reason: impl Into<String>) -> Self {
        Self::Deny {
            reason: Patch::Value(reason.into()),
        }
    }
    /// An explicit JSON value is required; null is a valid returned value.
    pub fn returned(value: Value) -> Self {
        Self::Returned(value)
    }
    pub fn failed(message: impl Into<String>) -> Self {
        Self::Failed(message.into())
    }
}
pub(crate) fn answers_wire(answers: HashMap<String, Answer>) -> models::Resume {
    let mut request = models::Resume::new(HashMap::new(), HashMap::new());
    for (id, answer) in answers {
        match answer {
            Answer::Approve => {
                request
                    .approvals
                    .insert(id, models::ApprovalDecision::Approve(Box::default()));
            }
            Answer::Deny { reason } => {
                request.approvals.insert(
                    id,
                    models::ApprovalDecision::Deny(Box::new(models::Deny {
                        reason: match reason {
                            Patch::Omit => None,
                            Patch::Null => Some(None),
                            Patch::Value(value) => Some(Some(value)),
                        },
                        ..Default::default()
                    })),
                );
            }
            Answer::Returned(value) => {
                request.calls.insert(
                    id,
                    models::CallResult::Returned(Box::new(models::Returned::new(
                        models::returned::Status::Returned,
                        Some(value),
                    ))),
                );
            }
            Answer::Failed(message) => {
                request.calls.insert(
                    id,
                    models::CallResult::Failed(Box::new(models::Failed::new(
                        message,
                        models::failed::Status::Failed,
                    ))),
                );
            }
        }
    }
    request
}
pub(crate) fn request_key(key: Option<String>) -> Result<String, Error> {
    match key {
        Some(key) if !key.is_empty() => Ok(key),
        Some(_) => Err(Error::InvalidInput),
        None => {
            let mut bytes = [0u8; 16];
            getrandom::fill(&mut bytes).map_err(|_| Error::InvalidInput)?;
            Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
        }
    }
}

pub fn text_payload(text: impl Into<String>) -> models::MessagePayload {
    Input::parts([InputPart::text(text)]).into_wire()
}
