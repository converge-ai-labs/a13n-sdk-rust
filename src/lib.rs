#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
mod assets;
mod client;
mod conversation;
mod desktop_overlay;
mod error;
mod events;
mod generated;
mod item_patch;
mod models_ext;
mod preview;
#[cfg(feature = "realtime")]
mod realtime;
mod request;
pub(crate) mod resources;
pub mod streaming;
pub mod webhooks;
mod workflow;
pub use assets::{AssetSource, AssetUploadRequest};
pub use client::{ApiError, BinaryResponse, Client, ClientBuilder, Error, Secret, UploadFile};
pub use conversation::{
    ApprovalHandler, Chat, ConversationRequest, ResumeRequest, RunMode, RunStream, StepHandler,
    StreamMode, SubmitMode, ToolHandler, ToolLoopConfig,
};
pub use desktop_overlay::{
    DesktopOverlayFrame, DesktopOverlaySnapshot, OverlayArrow, OverlayArrowKind, OverlayCursor,
    OverlayItem, OverlayLabel, OverlayLabelKind, OverlayPoint, OverlayPointKind, OverlayShape,
    OverlayShapeKind, OverlayTarget, OverlayTone,
};
pub use error::{ProtocolError, ProtocolKind, TransportError, TransportKind, TransportStage};
pub use events::{
    AgUiEvent, Citation, CitationAnchor, CitationAnchorKind, CitationSource, TextCitationsEvent,
    TextMessage,
};
pub use generated::models::RunOptions;
pub use generated::models::{
    Agent, Asset, Delivery, EntryStatus, RunStatus, RunView as Run, ThreadDetail as Thread,
};
pub use generated::public_api::*;
pub use item_patch::apply_item_patch;
pub use models_ext::Patch;
pub use preview::{PreviewInterruptedError, PreviewInterruptedKind};
#[cfg(feature = "realtime")]
pub use realtime::{RealtimeEvent, RealtimeSession};
pub use request::RawResponse;
pub use workflow::{Answer, Input, InputPart};
pub type InboxEntryHandle = ThreadsHandleInboxHandle;
pub type AgentHandle = AgentsHandle;
pub type RunHandle = RunsHandle;
pub type ThreadHandle = ThreadsHandle;

/// Data models for the public resource methods.
pub mod models {
    include!("generated/public_models.rs");
}

/// Low-level Service wire bindings for the separately versioned CLI.
#[doc(hidden)]
#[cfg(feature = "raw")]
pub mod raw {
    pub use crate::client::{CallError, Response};
    pub use crate::generated::{apis, models};
    #[doc(hidden)]
    pub use crate::request::retry_delay;
    pub mod resources {
        pub use crate::resources::*;
    }
    pub async fn session_stream(
        client: &crate::Client,
        id: &str,
        options: crate::streaming::SessionStreamOptions,
    ) -> Result<crate::streaming::SessionStream, crate::Error> {
        crate::streaming::SessionStream::open_owned(client.clone(), id.into(), options, false).await
    }
    pub async fn thread_stream(
        client: &crate::Client,
        id: &str,
        options: crate::streaming::StreamOptions,
    ) -> Result<crate::streaming::ThreadStream, crate::Error> {
        crate::streaming::ThreadStream::open_owned(client.clone(), id.into(), options).await
    }
    pub use crate::workflow::text_input;
    /// Preserve dispatch evidence for a wire-level mutation without retrying it.
    pub async fn mutation<T>(
        client: &crate::Client,
        operation: &'static str,
        key: String,
        invoke: impl AsyncFnOnce(&crate::Client) -> Result<T, crate::Error>,
    ) -> Result<T, crate::Error> {
        client.mutation(operation, key, None, invoke).await
    }
    pub fn resources(client: &crate::Client) -> resources::ServiceResources<'_> {
        client.raw_resources()
    }
}
