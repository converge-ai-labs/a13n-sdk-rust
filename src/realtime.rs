//! WebSocket PCM transport for a Realtime ticket.
use crate::{
    Client, DesktopOverlayFrame, Error, Realtime, RunHandle,
    generated::models::{RealtimeSessionTicket, RunStatus, RunView},
};
use bytes::Bytes;
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use std::{sync::Arc, time::Duration};
use tokio::net::TcpStream;
use tokio_tungstenite::{
    Connector, MaybeTlsStream, WebSocketStream, connect_async_tls_with_config,
    tungstenite::{Message, client::IntoClientRequest, http::header::SEC_WEBSOCKET_PROTOCOL},
};

const PROTOCOL: &str = "a13n.realtime.v1";

/// Server messages and raw little-endian, signed 16-bit audio.
#[derive(Debug)]
#[non_exhaustive]
pub enum RealtimeEvent {
    Accepted {
        run_id: String,
        thread_id: String,
        session_id: String,
    },
    Ready {
        supports_interruption: bool,
        audio_input_hz: u32,
        audio_output_hz: u32,
        /// PCM compatibility rate; WebRTC readiness has no `audio_hz`.
        audio_hz: Option<u32>,
    },
    Pcm(Bytes),
    PlaybackPosition {
        offset: u64,
    },
    Transcript {
        message_id: String,
        role: String,
        text: String,
        final_chunk: bool,
    },
    Interrupted,
    InputDiscontinuity,
    PlaybackStart,
    PlaybackEnd,
    BargeIn,
    ApprovalRequired {
        call_id: String,
        name: String,
        arguments: String,
    },
    ApprovalExpired {
        call_id: String,
    },
    LimitWarning {
        remaining_seconds: u64,
    },
    Ending {
        reason: String,
    },
    Draining,
    /// A WebRTC signaling frame; the PCM client does not negotiate media.
    WebRtcAnswer {
        sdp: String,
    },
    Error {
        code: String,
        message: String,
        recoverable: bool,
    },
    Sealed {
        run_id: String,
        status: RunStatus,
        reason: Option<String>,
    },
    DesktopOverlay(DesktopOverlayFrame),
    Unknown(Value),
}
impl Realtime {
    /// Redeem a single-use PCM ticket. Do not reuse tickets after disconnect.
    pub async fn connect(&self, ticket: RealtimeSessionTicket) -> Result<RealtimeSession, Error> {
        if ticket.subprotocol
            != crate::generated::models::realtime_session_ticket::Subprotocol::A13nRealtimeV1
        {
            return Err(Error::InvalidInput);
        }
        let client = &self.0.client;
        let url = websocket_url(client.base_url(), &ticket.websocket_path)?;
        let mut request = url
            .as_str()
            .into_client_request()
            .map_err(|_| Error::InvalidInput)?;
        let mut protocols = format!("{PROTOCOL}, {}", ticket.ticket)
            .parse::<tokio_tungstenite::tungstenite::http::HeaderValue>()
            .map_err(|_| Error::InvalidInput)?;
        protocols.set_sensitive(true);
        request
            .headers_mut()
            .insert(SEC_WEBSOCKET_PROTOCOL, protocols);
        let connector = if url.scheme() == "wss" {
            Some(tls(client)?)
        } else {
            None
        };
        let (socket, response) = tokio::time::timeout(
            Duration::from_secs(10),
            connect_async_tls_with_config(request, None, false, connector),
        )
        .await
        .map_err(|_| Error::Timeout)?
        .map_err(|_| Error::RealtimeConnection)?;
        if response
            .headers()
            .get(SEC_WEBSOCKET_PROTOCOL)
            .and_then(|value| value.to_str().ok())
            != Some(PROTOCOL)
        {
            return Err(Error::RealtimeConnection);
        }
        Ok(RealtimeSession {
            run: client.runs().handle(ticket.run_id),
            socket,
            ended: false,
        })
    }
}
fn websocket_url(base: &url::Url, path: &str) -> Result<url::Url, Error> {
    if !path.starts_with('/')
        || path.contains("//")
        || path.contains(['\\', '?', '#'])
        || path.bytes().any(|byte| byte.is_ascii_control())
    {
        return Err(Error::InvalidInput);
    }
    // The route in the ticket is Service-relative, even when its path starts with `/`.
    let prefix = base.path().trim_end_matches('/');
    let lower = path.to_ascii_lowercase();
    if lower.contains("%2f")
        || lower.contains("%5c")
        || lower
            .split('/')
            .any(|segment| matches!(segment.replace("%2e", ".").as_str(), "." | ".."))
    {
        return Err(Error::InvalidInput);
    }
    let mut url = base
        .join(&format!("{prefix}{path}"))
        .map_err(|_| Error::InvalidInput)?;
    if url.origin() != base.origin()
        || url.query().is_some()
        || url.fragment().is_some()
        || !url
            .path()
            .strip_prefix(prefix)
            .is_some_and(|suffix| suffix.starts_with('/'))
    {
        return Err(Error::InvalidInput);
    }
    let scheme = if base.scheme() == "https" {
        "wss"
    } else {
        "ws"
    };
    url.set_scheme(scheme).map_err(|_| Error::InvalidInput)?;
    Ok(url)
}

fn tls(client: &Client) -> Result<Connector, Error> {
    use rustls::pki_types::{CertificateDer, pem::PemObject};
    let mut roots = rustls::RootCertStore::empty();
    roots.add_parsable_certificates(rustls_native_certs::load_native_certs().certs);
    for pem in client.ca_bundles() {
        for cert in CertificateDer::pem_slice_iter(pem) {
            roots
                .add(cert.map_err(|_| Error::InvalidCa)?)
                .map_err(|_| Error::InvalidCa)?;
        }
    }
    let config = rustls::ClientConfig::builder()
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(Connector::Rustls(Arc::new(config)))
}

pub struct RealtimeSession {
    run: RunHandle,
    socket: WebSocketStream<MaybeTlsStream<TcpStream>>,
    ended: bool,
}
impl RealtimeSession {
    pub fn run(&self) -> &RunHandle {
        &self.run
    }
    /// Send one mono PCM16LE frame of 2–16,384 bytes.
    pub async fn pcm(&mut self, samples_le: Bytes) -> Result<(), Error> {
        if !(2..=16_384).contains(&samples_le.len()) || !samples_le.len().is_multiple_of(2) {
            return Err(Error::InvalidInput);
        }
        self.socket
            .send(Message::Binary(samples_le))
            .await
            .map_err(|_| Error::RealtimeConnection)
    }
    async fn command(&mut self, value: Value) -> Result<(), Error> {
        self.socket
            .send(Message::Text(value.to_string().into()))
            .await
            .map_err(|_| Error::RealtimeConnection)
    }
    pub async fn input(&mut self, text: &str, asset_ids: &[String]) -> Result<(), Error> {
        if text.trim().is_empty() && asset_ids.is_empty() {
            return Err(Error::InvalidInput);
        }
        self.command(json!({"type":"input","text":text,"asset_ids":asset_ids}))
            .await
    }
    pub async fn audio_commit(&mut self) -> Result<(), Error> {
        self.command(json!({"type":"audio_commit"})).await
    }
    pub async fn interrupt(&mut self, played_bytes: u64) -> Result<(), Error> {
        self.command(json!({"type":"interrupt","played_bytes":played_bytes}))
            .await
    }
    pub async fn stop(&mut self) -> Result<(), Error> {
        self.command(json!({"type":"stop"})).await
    }
    pub async fn approve(&mut self, call_id: &str, approve: bool) -> Result<(), Error> {
        self.command(json!({"type":"approval","call_id":call_id,"approve":approve}))
            .await
    }
    pub async fn next(&mut self) -> Result<Option<RealtimeEvent>, Error> {
        while !self.ended {
            match self.socket.next().await {
                Some(Ok(Message::Text(text))) => {
                    let value =
                        serde_json::from_str(&text).map_err(|_| Error::RealtimeConnection)?;
                    let event = decode(value)?;
                    if let RealtimeEvent::Sealed { run_id, .. } = &event {
                        if run_id != self.run.id() {
                            return Err(Error::RealtimeConnection);
                        }
                        self.ended = true;
                    }
                    return Ok(Some(event));
                }
                Some(Ok(Message::Binary(bytes))) => return Ok(Some(RealtimeEvent::Pcm(bytes))),
                Some(Ok(Message::Close(_))) | None => self.ended = true,
                Some(Err(_)) => {
                    self.ended = true;
                    return Err(Error::RealtimeConnection);
                }
                _ => {}
            }
        }
        Ok(None)
    }
    /// Read the authoritative Run over HTTP, even if the WS closed before `sealed`.
    pub async fn result(self) -> Result<RunView, Error> {
        let Self { run, socket, .. } = self;
        drop(socket);
        run.result().await
    }
}
fn decode(value: Value) -> Result<RealtimeEvent, Error> {
    // `snapshot` identifies the overlay frame when the defaulted `type` is
    // absent. The frame decoder still validates any explicit `type`.
    if value.get("snapshot").is_some() || value["type"] == "desktop_overlay" {
        return serde_json::from_value(value)
            .map(RealtimeEvent::DesktopOverlay)
            .map_err(|_| Error::RealtimeConnection);
    }
    let text = |name| {
        value[name]
            .as_str()
            .map(str::to_owned)
            .ok_or(Error::RealtimeConnection)
    };
    let flag = |name| value[name].as_bool().ok_or(Error::RealtimeConnection);
    let count = |name| value[name].as_u64().ok_or(Error::RealtimeConnection);
    let rate = |name| u32::try_from(count(name)?).map_err(|_| Error::RealtimeConnection);
    Ok(
        match value["type"].as_str().ok_or(Error::RealtimeConnection)? {
            "accepted" => RealtimeEvent::Accepted {
                run_id: text("run_id")?,
                thread_id: text("thread_id")?,
                session_id: text("session_id")?,
            },
            "ready" if flag("accepts_text")? => RealtimeEvent::Ready {
                supports_interruption: flag("supports_interruption")?,
                audio_input_hz: rate("audio_input_hz")?,
                audio_output_hz: rate("audio_output_hz")?,
                audio_hz: match value.get("transport") {
                    None => Some(rate("audio_hz")?),
                    Some(transport) if transport == "webrtc" => None,
                    _ => return Err(Error::RealtimeConnection),
                },
            },
            "ready" => return Err(Error::RealtimeConnection),
            "playback_position" => RealtimeEvent::PlaybackPosition {
                offset: count("offset")?,
            },
            "transcript" => RealtimeEvent::Transcript {
                message_id: text("message_id")?,
                role: match value["role"].as_str() {
                    Some(role @ ("assistant" | "user")) => role.into(),
                    _ => return Err(Error::RealtimeConnection),
                },
                text: text("text")?,
                final_chunk: flag("final")?,
            },
            "interrupted" => RealtimeEvent::Interrupted,
            "input_discontinuity" => RealtimeEvent::InputDiscontinuity,
            "playback_start" => RealtimeEvent::PlaybackStart,
            "playback_end" => RealtimeEvent::PlaybackEnd,
            "barge_in" => RealtimeEvent::BargeIn,
            "approval_required" => RealtimeEvent::ApprovalRequired {
                call_id: text("call_id")?,
                name: text("name")?,
                arguments: text("arguments")?,
            },
            "approval_expired" => RealtimeEvent::ApprovalExpired {
                call_id: text("call_id")?,
            },
            "limit_warning" if value["reason"] == "duration_limit" => RealtimeEvent::LimitWarning {
                remaining_seconds: count("remaining_seconds")?,
            },
            "ending" => RealtimeEvent::Ending {
                reason: text("reason")?,
            },
            "draining" if value["code"] == "worker_draining" => RealtimeEvent::Draining,
            "limit_warning" | "draining" => return Err(Error::RealtimeConnection),
            "answer" => RealtimeEvent::WebRtcAnswer { sdp: text("sdp")? },
            "error" => RealtimeEvent::Error {
                code: text("code")?,
                message: text("message")?,
                recoverable: match value["recoverable"] {
                    Value::Bool(true) => true,
                    Value::Null => false,
                    _ => return Err(Error::RealtimeConnection),
                },
            },
            "sealed" => RealtimeEvent::Sealed {
                run_id: text("run_id")?,
                status: match value["status"].as_str() {
                    Some("completed") => RunStatus::Completed,
                    Some("failed") => RunStatus::Failed,
                    Some("cancelled") => RunStatus::Cancelled,
                    _ => return Err(Error::RealtimeConnection),
                },
                reason: match &value["reason"] {
                    Value::String(reason) => Some(reason.clone()),
                    Value::Null => None,
                    _ => return Err(Error::RealtimeConnection),
                },
            },
            _ => RealtimeEvent::Unknown(value),
        },
    )
}
