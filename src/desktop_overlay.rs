//! Typed Desktop Overlay payloads shared by Realtime and AG-UI.
use serde::{Deserialize, Serialize};

/// A server-published desktop annotation snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesktopOverlayFrame {
    #[serde(rename = "type", default)]
    kind: DesktopOverlayFrameType,
    pub snapshot: DesktopOverlaySnapshot,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum DesktopOverlayFrameType {
    #[default]
    DesktopOverlay,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesktopOverlaySnapshot {
    pub revision: i64,
    #[serde(deserialize_with = "Option::deserialize")]
    pub target: Option<OverlayTarget>,
    pub items: Vec<OverlayItem>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub virtual_cursor: Option<OverlayCursor>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub ttl_ms: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
// Each payload requires its own `kind`, so the branches are disjoint even
// though Box and Ellipse share the same shape payload.
#[serde(untagged)]
pub enum OverlayItem {
    Point(OverlayPoint),
    Label(OverlayLabel),
    Shape(OverlayShape),
    Arrow(OverlayArrow),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OverlayPointKind {
    Point,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OverlayLabelKind {
    Label,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OverlayShapeKind {
    Box,
    Ellipse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OverlayArrowKind {
    Arrow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OverlayTone {
    Accent,
    Info,
    Warning,
    Success,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverlayPoint {
    pub kind: OverlayPointKind,
    pub id: String,
    #[serde(deserialize_with = "Option::deserialize")]
    pub label: Option<String>,
    pub tone: OverlayTone,
    pub x: u16,
    pub y: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverlayLabel {
    pub kind: OverlayLabelKind,
    pub id: String,
    #[serde(deserialize_with = "Option::deserialize")]
    pub label: Option<String>,
    pub tone: OverlayTone,
    pub x: u16,
    pub y: u16,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverlayShape {
    pub kind: OverlayShapeKind,
    pub id: String,
    #[serde(deserialize_with = "Option::deserialize")]
    pub label: Option<String>,
    pub tone: OverlayTone,
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverlayArrow {
    pub kind: OverlayArrowKind,
    pub id: String,
    #[serde(deserialize_with = "Option::deserialize")]
    pub label: Option<String>,
    pub tone: OverlayTone,
    pub x1: u16,
    pub y1: u16,
    pub x2: u16,
    pub y2: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverlayTarget {
    #[serde(deserialize_with = "Option::deserialize")]
    pub mount: Option<String>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub target_id: Option<String>,
    pub share_epoch: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverlayCursor {
    pub x: u16,
    pub y: u16,
    pub action: String,
}
