//! Verify and decode a Standard Webhooks delivery from its original bytes.
use crate::generated::models::{
    BudgetMetric, BudgetMode, BudgetPeriod, BudgetScope, OccurrenceSummary, RunStatus,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use chrono::{DateTime, FixedOffset};
use reqwest::header::HeaderMap;
use ring::hmac;
use serde::{Deserialize, Serialize};
use std::{
    fmt,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum WebhookError {
    MissingHeader(&'static str),
    InvalidTimestamp,
    OutsideTolerance,
    InvalidSecret,
    InvalidSignature,
    InvalidPayload,
}
impl fmt::Display for WebhookError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingHeader(name) => write!(f, "Missing or invalid {name} header"),
            Self::InvalidTimestamp => f.write_str("Invalid webhook timestamp"),
            Self::OutsideTolerance => {
                f.write_str("Webhook timestamp falls outside the replay tolerance")
            }
            Self::InvalidSecret => f.write_str("Expected a whsec_ signing key"),
            Self::InvalidSignature => f.write_str("Webhook signature verification failed"),
            Self::InvalidPayload => {
                f.write_str("Signed webhook payload does not match its envelope")
            }
        }
    }
}
impl std::error::Error for WebhookError {}

#[derive(Clone, Debug, Deserialize, Serialize)]
/// Run fields included in webhook deliveries.
pub struct WebhookRun {
    pub id: String,
    pub session_id: Option<String>,
    pub thread_id: String,
    pub agent_id: String,
    pub agent_revision_id: String,
    pub status: RunStatus,
    pub trigger: serde_json::Value,
    pub wait_reason: Option<String>,
    pub failure: Option<serde_json::Value>,
    pub schedule_origin: Option<serde_json::Value>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AttemptSummary {
    pub id: String,
    pub number: u64,
    pub status: String,
    pub start_reason: Option<String>,
    pub yield_reason: Option<String>,
    pub failure: Option<serde_json::Value>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ScheduleSummary {
    pub id: String,
    pub session_id: Option<String>,
    pub agent_id: String,
    pub name: String,
    pub state: String,
    pub pause_reason: Option<String>,
    pub version: u64,
}
/// Policy fields captured when a periodic budget emits an alert.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BudgetSummary {
    pub id: String,
    pub scope: BudgetScope,
    #[serde(deserialize_with = "Option::deserialize")]
    pub agent_id: Option<String>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub principal_id: Option<String>,
    pub metric: BudgetMetric,
    pub mode: BudgetMode,
    pub period: BudgetPeriod,
    pub timezone: String,
    #[serde(deserialize_with = "Option::deserialize")]
    pub reset_day: Option<i32>,
    pub reset_hour: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BudgetAlertKind {
    Warning,
    Exceeded,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BudgetAlert {
    pub id: String,
    pub kind: BudgetAlertKind,
    pub period_start: DateTime<FixedOffset>,
    pub period_end: DateTime<FixedOffset>,
    pub threshold_percent: i32,
    pub limit_amount: String,
    pub observed_amount: String,
    pub unpriced_requests: u64,
}

#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum Event {
    Run {
        run: WebhookRun,
        attempt: Option<AttemptSummary>,
    },
    RunAttempt {
        run: WebhookRun,
        attempt: AttemptSummary,
    },
    Schedule(ScheduleSummary),
    Occurrence(Box<OccurrenceSummary>),
    Budget {
        budget: BudgetSummary,
        alert: BudgetAlert,
    },
    Unknown(serde_json::Value),
}
#[derive(Clone, Debug)]
pub struct WebhookEvent {
    pub delivery_id: String,
    pub kind: String,
    pub occurred_at: chrono::DateTime<chrono::FixedOffset>,
    pub workspace_id: String,
    pub event: Event,
}

/// Authenticate a delivery. Keep `delivery_id` as the deduplication key for side effects.
pub fn unwrap(
    raw_body: &[u8],
    headers: &HeaderMap,
    secret: &str,
    tolerance: Duration,
) -> Result<WebhookEvent, WebhookError> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| WebhookError::InvalidTimestamp)?
        .as_secs();
    verify(raw_body, headers, secret, tolerance, now)
}
fn verify(
    raw_body: &[u8],
    headers: &HeaderMap,
    secret: &str,
    tolerance: Duration,
    now: u64,
) -> Result<WebhookEvent, WebhookError> {
    let header = |name| {
        headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .filter(|value| !value.is_empty())
            .ok_or(WebhookError::MissingHeader(name))
    };
    let delivery_id = header("webhook-id")?;
    let timestamp = header("webhook-timestamp")?;
    let signatures = header("webhook-signature")?;
    let stamp: u64 = timestamp
        .parse()
        .map_err(|_| WebhookError::InvalidTimestamp)?;
    if now.abs_diff(stamp) > tolerance.as_secs() {
        return Err(WebhookError::OutsideTolerance);
    }
    let secret = STANDARD
        .decode(
            secret
                .strip_prefix("whsec_")
                .ok_or(WebhookError::InvalidSecret)?,
        )
        .ok()
        .filter(|bytes| !bytes.is_empty())
        .ok_or(WebhookError::InvalidSecret)?;
    let mut signed = format!("{delivery_id}.{timestamp}.").into_bytes();
    signed.extend_from_slice(raw_body);
    let key = hmac::Key::new(hmac::HMAC_SHA256, &secret);
    let mut matched = false;
    for signature in signatures.split_ascii_whitespace() {
        if let Some(value) = signature.strip_prefix("v1,")
            && let Ok(mac) = STANDARD.decode(value)
        {
            matched |= hmac::verify(&key, &signed, &mac).is_ok();
        }
    }
    if !matched {
        return Err(WebhookError::InvalidSignature);
    }
    #[derive(Deserialize)]
    struct Envelope {
        id: String,
        #[serde(rename = "type")]
        kind: String,
        occurred_at: chrono::DateTime<chrono::FixedOffset>,
        workspace_id: String,
    }
    let parsed: Envelope =
        serde_json::from_slice(raw_body).map_err(|_| WebhookError::InvalidPayload)?;
    if parsed.id != delivery_id {
        return Err(WebhookError::InvalidPayload);
    }
    let invalid = WebhookError::InvalidPayload;
    let event = match parsed.kind.as_str() {
        "budget.warning" | "budget.exceeded" => {
            #[derive(Deserialize)]
            struct BudgetPayload {
                budget: BudgetSummary,
                alert: BudgetAlert,
            }
            let BudgetPayload { budget, alert } =
                serde_json::from_slice(raw_body).map_err(|_| invalid)?;
            if (parsed.kind == "budget.warning") != (alert.kind == BudgetAlertKind::Warning) {
                return Err(invalid);
            }
            Event::Budget { budget, alert }
        }
        _ => match parsed.kind.split_once('.').map(|(domain, _)| domain) {
            Some(domain @ ("run" | "run_attempt")) => {
                #[derive(Deserialize)]
                struct RunPayload {
                    run: WebhookRun,
                    attempt: Option<AttemptSummary>,
                }
                let RunPayload { run, attempt } =
                    serde_json::from_slice(raw_body).map_err(|_| invalid)?;
                if domain == "run_attempt" {
                    Event::RunAttempt {
                        run,
                        attempt: attempt.ok_or(invalid)?,
                    }
                } else {
                    Event::Run { run, attempt }
                }
            }
            Some("schedule") => {
                #[derive(Deserialize)]
                struct SchedulePayload {
                    schedule: ScheduleSummary,
                }
                let payload: SchedulePayload =
                    serde_json::from_slice(raw_body).map_err(|_| invalid)?;
                Event::Schedule(payload.schedule)
            }
            Some("schedule_occurrence") => {
                #[derive(Deserialize)]
                struct OccurrencePayload {
                    occurrence: Box<OccurrenceSummary>,
                }
                let payload: OccurrencePayload =
                    serde_json::from_slice(raw_body).map_err(|_| invalid)?;
                Event::Occurrence(payload.occurrence)
            }
            _ => Event::Unknown(serde_json::from_slice(raw_body).map_err(|_| invalid)?),
        },
    };
    Ok(WebhookEvent {
        delivery_id: delivery_id.into(),
        kind: parsed.kind,
        occurred_at: parsed.occurred_at,
        workspace_id: parsed.workspace_id,
        event,
    })
}
