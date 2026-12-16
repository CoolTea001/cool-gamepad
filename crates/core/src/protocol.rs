//! IPC vocabulary shared by the daemon, the transport crate and the GUI.

use crate::input::{FaceStyle, Pad};
use crate::mapping::{Source, Target};
use serde::{Deserialize, Serialize};

/// Bump when a request or snapshot shape changes incompatibly.
pub const PROTOCOL_VERSION: u32 = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureKind {
    Binding,
    Toggle,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LogRow {
    /// Milliseconds since the Unix epoch; the GUI formats local time.
    pub at_ms: u64,
    pub label: String,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BindingView {
    pub index: usize,
    pub source: Source,
    pub source_label: String,
    pub target: Target,
    pub target_label: String,
    pub active: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CaptureView {
    pub active: bool,
    pub kind: Option<CaptureKind>,
    pub captured_buttons: Option<u16>,
    pub captured_label: Option<String>,
}

/// Everything the configuration window needs for one repaint.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub protocol: u32,
    pub daemon_version: String,
    pub platform: String,
    pub pad: Pad,
    pub device: Option<String>,
    pub style: FaceStyle,
    pub poll_hz: u32,
    pub error: Option<String>,
    pub enabled: bool,
    pub toggle_combo: Option<u16>,
    pub toggle_combo_label: Option<String>,
    pub bindings: Vec<BindingView>,
    pub capture: CaptureView,
    pub inject_blocked: bool,
    pub save_failed: bool,
    pub autostart: bool,
    pub config_path: String,
    pub log: Vec<LogRow>,
    pub flash: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Request {
    Snapshot,
    SetEnabled {
        enabled: bool,
    },
    SetBinding {
        source: Source,
        target: Target,
    },
    RemoveBinding {
        source: Source,
    },
    ClearBindings,
    SetToggleCombo {
        combo: Option<u16>,
    },
    StartCapture {
        kind: CaptureKind,
    },
    CancelCapture,
    FinishBinding {
        source: Source,
        target: Target,
    },
    FinishToggle {
        combo: u16,
    },
    SetAutostart {
        enabled: bool,
    },
    Shutdown,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Response {
    State { snapshot: Snapshot },
    Error { message: String },
}

impl Response {
    pub fn state(snapshot: Snapshot) -> Self {
        Self::State { snapshot }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self::Error {
            message: message.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::KeyCode;

    #[test]
    fn requests_use_the_documented_json_shape() {
        let request = Request::StartCapture {
            kind: CaptureKind::Binding,
        };
        let json = serde_json::to_string(&request).unwrap();
        assert_eq!(json, "{\"op\":\"start_capture\",\"kind\":\"binding\"}");

        let target = Target::Keys {
            keys: vec![KeyCode::ControlLeft, KeyCode::KeyK],
        };
        let json = serde_json::to_string(&target).unwrap();
        assert_eq!(
            json,
            "{\"type\":\"keys\",\"keys\":[\"ControlLeft\",\"KeyK\"]}"
        );

        let source = Source::Buttons { mask: 0x1000 };
        let json = serde_json::to_string(&source).unwrap();
        assert_eq!(json, "{\"type\":\"buttons\",\"mask\":4096}");
    }
}
