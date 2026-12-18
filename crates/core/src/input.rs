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

/// Human-readable label for one Xbox-layout button bit.
pub fn button_label(bit: u16) -> Option<&'static str> {
    BUTTONS
        .iter()
        .find(|(candidate, _)| *candidate == bit)
        .map(|(_, name)| *name)
}

/// `LB + X`, `A + B`, ... for a button mask.
pub fn buttons_label(mask: u16) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for &(bit, label) in BUTTONS {
        if mask & bit == 0 {
            continue;
        }
        if !parts.contains(&label) {
            parts.push(label);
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
    fn buttons_use_xbox_letters() {
        assert_eq!(buttons_label(BTN_A | BTN_B), "A + B");
        assert_eq!(
            buttons_label(BTN_A | BTN_LEFT_SHOULDER),
            "LB + A"
        );
        assert_eq!(buttons_label(BTN_X | BTN_Y), "X + Y");
    }

    #[test]
    fn empty_mask_prints_none() {
        assert_eq!(buttons_label(0), "None");
    }
}
