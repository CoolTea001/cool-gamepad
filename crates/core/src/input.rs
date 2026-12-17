//! Controller model shared by the mapping engine, the injector and the GUI.

use serde::{Deserialize, Serialize};

pub const BTN_DPAD_UP: u16 = 0x0001;
pub const BTN_DPAD_DOWN: u16 = 0x0002;
pub const BTN_DPAD_LEFT: u16 = 0x0004;
pub const BTN_DPAD_RIGHT: u16 = 0x0008;
pub const BTN_START: u16 = 0x0010;
pub const BTN_BACK: u16 = 0x0020;
pub const BTN_LEFT_THUMB: u16 = 0x0040;
pub const BTN_RIGHT_THUMB: u16 = 0x0080;
pub const BTN_LEFT_SHOULDER: u16 = 0x0100;
pub const BTN_RIGHT_SHOULDER: u16 = 0x0200;
pub const BTN_A: u16 = 0x1000;
pub const BTN_B: u16 = 0x2000;
pub const BTN_X: u16 = 0x4000;
pub const BTN_Y: u16 = 0x8000;

pub const FACE_MASK: u16 = BTN_A | BTN_B | BTN_X | BTN_Y;

/// Every bit the model knows. Masks from the UI (or a simulated pad) are
/// filtered through this so a stray bit can never make a binding look pressed.
pub const BUTTON_MASK: u16 = BTN_DPAD_UP
    | BTN_DPAD_DOWN
    | BTN_DPAD_LEFT
    | BTN_DPAD_RIGHT
    | BTN_START
    | BTN_BACK
    | BTN_LEFT_THUMB
    | BTN_RIGHT_THUMB
    | BTN_LEFT_SHOULDER
    | BTN_RIGHT_SHOULDER
    | FACE_MASK;

pub const BUTTONS: &[(u16, &str)] = &[
    (BTN_DPAD_UP, "D-Pad Up"),
    (BTN_DPAD_DOWN, "D-Pad Down"),
    (BTN_DPAD_LEFT, "D-Pad Left"),
    (BTN_DPAD_RIGHT, "D-Pad Right"),
    (BTN_START, "Start"),
    (BTN_BACK, "Back"),
    (BTN_LEFT_THUMB, "L3"),
    (BTN_RIGHT_THUMB, "R3"),
    (BTN_LEFT_SHOULDER, "LB"),
    (BTN_RIGHT_SHOULDER, "RB"),
    (BTN_A, "A"),
    (BTN_B, "B"),
    (BTN_X, "X"),
    (BTN_Y, "Y"),
];

/// Face-button printing of the controller family. Physical positions drive the
/// labels: `BTN_A` is always the south button, so a Switch pad prints it "B".
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FaceStyle {
    #[default]
    Xbox,
    Nintendo,
    PlayStation,
}

impl FaceStyle {
    /// Printed label for a face button, following its physical position.
    pub fn label(self, bit: u16) -> &'static str {
        match (self, bit) {
            (FaceStyle::Xbox, BTN_A) => "A",
            (FaceStyle::Xbox, BTN_B) => "B",
            (FaceStyle::Xbox, BTN_X) => "X",
            (FaceStyle::Xbox, BTN_Y) => "Y",
            (FaceStyle::Nintendo, BTN_A) => "B",
            (FaceStyle::Nintendo, BTN_B) => "A",
            (FaceStyle::Nintendo, BTN_X) => "Y",
            (FaceStyle::Nintendo, BTN_Y) => "X",
            (FaceStyle::PlayStation, BTN_A) => "×",
            (FaceStyle::PlayStation, BTN_B) => "○",
            (FaceStyle::PlayStation, BTN_X) => "□",
            (FaceStyle::PlayStation, BTN_Y) => "△",
            _ => "",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pad {
    pub connected: bool,
    pub buttons: u16,
    pub lt: u8,
    pub rt: u8,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
}

impl Pad {
    pub fn button(&self, bit: u16) -> bool {
        self.buttons & bit != 0
    }
}

/// Human-readable label for one button bit in the controller's family style.
pub fn button_label(style: FaceStyle, bit: u16) -> Option<&'static str> {
    if bit & FACE_MASK != 0 {
        let label = style.label(bit);
        if !label.is_empty() {
            return Some(label);
        }
    }
    BUTTONS
        .iter()
        .find(|(candidate, _)| *candidate == bit)
        .map(|(_, name)| *name)
}

/// `LB + X`, `A + B`, ... for a button mask.
pub fn buttons_label(mask: u16, style: FaceStyle) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for &(bit, _) in BUTTONS {
        if mask & bit == 0 {
            continue;
        }
        if let Some(label) = button_label(style, bit) {
            if !label.is_empty() && !parts.contains(&label) {
                parts.push(label);
            }
        }
    }
    if parts.is_empty() {
        if mask == 0 {
            "None".to_string()
        } else {
            format!("Buttons {mask:04X}")
        }
    } else {
        parts.join(" + ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_follow_controller_family() {
        assert_eq!(buttons_label(BTN_A | BTN_B, FaceStyle::Xbox), "A + B");
        assert_eq!(buttons_label(BTN_A | BTN_B, FaceStyle::Nintendo), "B + A");
        assert_eq!(
            buttons_label(BTN_A | BTN_LEFT_SHOULDER, FaceStyle::PlayStation),
            "LB + ×"
        );
    }

    #[test]
    fn empty_mask_prints_none() {
        assert_eq!(buttons_label(0, FaceStyle::Xbox), "None");
    }
}
