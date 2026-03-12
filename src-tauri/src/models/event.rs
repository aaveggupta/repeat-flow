use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapturedEvent {
    pub id: String,
    pub session_id: String,
    pub timestamp: DateTime<Utc>,
    pub event_type: EventType,
    pub target: Option<EventTarget>,
    pub value: Option<String>,
    pub window_title: String,
    pub app_name: String,
    pub coordinates: Option<Coordinates>,
}

impl CapturedEvent {
    pub fn new(
        session_id: &str,
        event_type: EventType,
        window_title: String,
        app_name: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            session_id: session_id.to_string(),
            timestamp: Utc::now(),
            event_type,
            target: None,
            value: None,
            window_title,
            app_name,
            coordinates: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum EventType {
    MouseClick,
    MouseDoubleClick,
    MouseRightClick,
    KeyPress,
    KeyCombo,
    TextInput,
    WindowFocus,
    WindowClose,
    Scroll,
    DragDrop,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventTarget {
    pub role: Option<String>,
    pub title: Option<String>,
    pub label: Option<String>,
    pub identifier: Option<String>,
    pub hierarchy: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Coordinates {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureSession {
    pub id: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub watched_apps: Vec<String>,
    pub event_count: usize,
    pub status: SessionStatus,
    /// Number of events dropped due to backpressure.  Not persisted to
    /// DB — only meaningful in the in-memory session sent via IPC.
    #[serde(default)]
    pub dropped_events: usize,
}

impl CaptureSession {
    pub fn new(watched_apps: Vec<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            started_at: Utc::now(),
            ended_at: None,
            watched_apps,
            event_count: 0,
            status: SessionStatus::Active,
            dropped_events: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum SessionStatus {
    Active,
    Completed,
    Cancelled,
}
