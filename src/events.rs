//! Typed AG-UI text and Service custom events, without a display reducer.
use crate::{DesktopOverlaySnapshot, Error, ProtocolError, ProtocolKind, generated::models};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::collections::HashMap;

/// Citation carried inside a text Item or an AG-UI custom event.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Citation {
    pub sources: Vec<CitationSource>,
    pub anchor: Option<CitationAnchor>,
}

/// Half-open Unicode code-point range in the text.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct CitationAnchor {
    pub kind: CitationAnchorKind,
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum CitationAnchorKind {
    Content,
    Marker,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[non_exhaustive]
pub enum CitationSource {
    Web {
        url: String,
        title: Option<String>,
        #[serde(default)]
        excerpts: Vec<String>,
    },
    Document {
        document_id: Option<String>,
        title: Option<String>,
        #[serde(default)]
        excerpts: Vec<String>,
    },
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct TextCitationsEvent {
    pub message_id: String,
    pub citations: Vec<Citation>,
    #[serde(default)]
    pub replace: bool,
}
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct TextMessage {
    pub text: String,
    #[serde(default)]
    pub citations: Vec<Citation>,
}
impl models::Item {
    /// Decode the committed text item, including citations and their anchors.
    pub fn text_message(&self) -> Result<Option<TextMessage>, serde_json::Error> {
        if self.kind != models::ItemKind::TextMessage {
            return Ok(None);
        }
        serde_json::from_value(serde_json::to_value(&self.content)?).map(Some)
    }
}
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum AgUiEvent {
    TextMessageStart { message_id: String, role: String },
    TextMessageContent { message_id: String, delta: String },
    TextMessageEnd { message_id: String },
    TextCitations(TextCitationsEvent),
    DesktopOverlay(DesktopOverlaySnapshot),
    UnknownEvent(Map<String, Value>),
}
impl AgUiEvent {
    pub fn decode(event: &Map<String, Value>) -> Result<Self, Error> {
        let field = |key| {
            event
                .get(key)
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(invalid)
        };
        Ok(match event.get("type").and_then(Value::as_str) {
            Some("TEXT_MESSAGE_START") => Self::TextMessageStart {
                message_id: field("messageId")?,
                role: field("role")?,
            },
            Some("TEXT_MESSAGE_CONTENT") => Self::TextMessageContent {
                message_id: field("messageId")?,
                delta: field("delta")?,
            },
            Some("TEXT_MESSAGE_END") => Self::TextMessageEnd {
                message_id: field("messageId")?,
            },
            Some("CUSTOM")
                if event.get("name").and_then(Value::as_str) == Some("a13n.text_citations") =>
            {
                Self::TextCitations(
                    serde_json::from_value(
                        event.get("value").ok_or_else(invalid)?["event"].clone(),
                    )
                    .map_err(|_| invalid())?,
                )
            }
            Some("CUSTOM")
                if event.get("name").and_then(Value::as_str) == Some("a13n.desktop.overlay") =>
            {
                let payload = event.get("value").ok_or_else(invalid)?["event"]["payload"].clone();
                Self::DesktopOverlay(serde_json::from_value(payload).map_err(|_| invalid())?)
            }
            _ => Self::UnknownEvent(event.clone()),
        })
    }
}
fn invalid() -> Error {
    ProtocolError::local(ProtocolKind::InvalidFrame)
}

#[derive(Default)]
pub(crate) struct Fragments(HashMap<String, Assembly>);
struct Assembly {
    count: usize,
    next: usize,
    data: String,
}
impl Fragments {
    pub fn is_pending(&self) -> bool {
        !self.0.is_empty()
    }
    pub fn clear(&mut self) {
        self.0.clear();
    }
    pub fn push(&mut self, event: Map<String, Value>) -> Result<Option<Map<String, Value>>, Error> {
        if event.get("type").and_then(Value::as_str) != Some("CUSTOM")
            || event.get("name").and_then(Value::as_str) != Some("a13n.stream.fragment")
        {
            return Ok(Some(event));
        }
        #[derive(Deserialize)]
        struct Fragment {
            id: String,
            index: usize,
            count: usize,
            data: String,
        }
        let Fragment {
            id,
            index,
            count,
            data,
        } = serde_json::from_value(event.get("value").cloned().ok_or_else(invalid)?)
            .map_err(|_| invalid())?;
        if count == 0 || index >= count || (index == 0 && self.0.len() >= 8) {
            return Err(invalid());
        }
        if index == 0 {
            self.0.insert(
                id.to_owned(),
                Assembly {
                    count,
                    next: 0,
                    data: String::new(),
                },
            );
        }
        let size: usize = self.0.values().map(|a| a.data.len()).sum();
        let assembly = self.0.get_mut(&id).ok_or_else(invalid)?;
        if assembly.next != index
            || assembly.count != count
            || size.saturating_add(data.len()) > 64 << 20
        {
            return Err(invalid());
        }
        assembly.data.push_str(&data);
        assembly.next += 1;
        if assembly.next != count {
            return Ok(None);
        }
        let assembly = self.0.remove(&id).ok_or_else(invalid)?;
        let complete: Map<String, Value> =
            serde_json::from_str(&assembly.data).map_err(|_| invalid())?;
        if complete.get("type").and_then(Value::as_str) != Some("CUSTOM") {
            return Err(invalid());
        }
        Ok(Some(complete))
    }
}
