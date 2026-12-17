//! Simulated controller state.
//!
//! The test page drives a virtual pad through the same `Pad` snapshot the
//! controller thread produces from `gilrs`, so "click a button and the app sees
//! it" is not a separate code path: it is the same engine, the same capture
//! wizard and the same snapshot the real hardware feeds.
//!
//! Only *state* lives here. Timing, delivery to the state machine and the
//! decision not to inject belong to the caller.

use crate::input::{FaceStyle, Pad, BUTTON_MASK};
use serde::{Deserialize, Serialize};

/// Virtual controller presented by the test page.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SimKind {
    #[default]
    Xbox,
    #[serde(rename = "switch")]
    Switch,
    PlayStation,
}

impl SimKind {
    /// Label printed in the device row, e.g. `Xbox 虚拟手柄`.
    pub fn device_name(self) -> &'static str {
        match self {
            Self::Xbox => "Xbox Virtual Controller",
            Self::Switch => "Switch Pro Virtual Controller",
            Self::PlayStation => "PlayStation Virtual Controller",
        }
    }

    /// Face-button printing of the family this pad emulates. The physical
    /// positions are shared, which is exactly why one virtual pad can stand in
    /// for all three.
    pub fn face_style(self) -> FaceStyle {
        match self {
            Self::Xbox => FaceStyle::Xbox,
            Self::Switch => FaceStyle::Nintendo,
            Self::PlayStation => FaceStyle::PlayStation,
        }
    }
}

/// What the test page is currently holding down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SimPad {
    pub on: bool,
    pub kind: SimKind,
    pub buttons: u16,
    pub lt: u8,
    pub rt: u8,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
}

impl SimPad {
    /// One call for "everything back to rest", used by release-all.
    pub fn rest(mut self) -> Self {
        self.buttons = 0;
        self.lt = 0;
        self.rt = 0;
        self.lx = 0;
        self.ly = 0;
        self.rx = 0;
        self.ry = 0;
        self
    }

    /// Turns the virtual pad on with nothing pressed, as if it was just
    /// plugged in.
    pub fn connect(mut self, kind: SimKind) -> Self {
        self.on = true;
        self.kind = kind;
        self.rest()
    }

    /// Back to "no virtual pad", so the real controller (if any) takes over.
    pub fn release(mut self) -> Self {
        self.on = false;
        self.rest()
    }

    /// Sets or clears a button bit. Bits the model does not know are dropped,
    /// so a bad mask from the UI can never look like a pressed button.
    pub fn set_button(mut self, bit: u16, down: bool) -> Self {
        let bit = bit & BUTTON_MASK;
        if down {
            self.buttons |= bit;
        } else {
            self.buttons &= !bit;
        }
        self
    }

    /// Replaces the whole button mask, filtered to known bits.
    pub fn with_buttons(mut self, mask: u16) -> Self {
        self.buttons = mask & BUTTON_MASK;
        self
    }

    pub fn set_trigger(mut self, source: SimTrigger, value: u8) -> Self {
        match source {
            SimTrigger::Lt => self.lt = value,
            SimTrigger::Rt => self.rt = value,
        }
        self
    }

    pub fn set_stick(mut self, stick: SimStick, x: i16, y: i16) -> Self {
        match stick {
            SimStick::Left => {
                self.lx = x;
                self.ly = y;
            }
            SimStick::Right => {
                self.rx = x;
                self.ry = y;
            }
        }
        self
    }

    /// The snapshot the engine consumes. `connected` mirrors `on` so the
    /// engine's safety release happens naturally when the pad is switched off.
    pub fn pad(self) -> Pad {
        Pad {
            connected: self.on,
            buttons: if self.on { self.buttons } else { 0 },
            lt: if self.on { self.lt } else { 0 },
            rt: if self.on { self.rt } else { 0 },
            lx: if self.on { self.lx } else { 0 },
            ly: if self.on { self.ly } else { 0 },
            rx: if self.on { self.rx } else { 0 },
            ry: if self.on { self.ry } else { 0 },
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SimTrigger {
    Lt,
    Rt,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SimStick {
    Left,
    Right,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{BTN_A, BTN_DPAD_LEFT};

    #[test]
    fn a_connected_sim_pad_reports_connected() {
        let pad = SimPad::default().connect(SimKind::Switch).pad();
        assert!(pad.connected);
        assert_eq!(pad.buttons, 0);
    }

    #[test]
    fn buttons_are_filtered_to_known_bits() {
        let sim = SimPad::default()
            .connect(SimKind::Xbox)
            .with_buttons(0xFFFF);
        assert_eq!(sim.buttons, BUTTON_MASK);
        assert_eq!(sim.pad().buttons, BUTTON_MASK);
    }

    #[test]
    fn pressing_and_releasing_a_button_only_touches_that_bit() {
        let sim = SimPad::default()
            .connect(SimKind::Xbox)
            .set_button(BTN_A, true)
            .set_button(BTN_DPAD_LEFT, true)
            .set_button(BTN_A, false);
        assert_eq!(sim.buttons, BTN_DPAD_LEFT);
    }

    #[test]
    fn releasing_the_virtual_pad_zeroes_every_field() {
        let sim = SimPad::default()
            .connect(SimKind::PlayStation)
            .set_button(BTN_A, true)
            .set_trigger(SimTrigger::Lt, 200)
            .set_stick(SimStick::Right, 9000, -9000)
            .release();
        let pad = sim.pad();
        assert!(!pad.connected);
        assert_eq!(pad, Pad::default());
    }

    #[test]
    fn families_map_to_face_styles() {
        assert_eq!(SimKind::Xbox.face_style(), FaceStyle::Xbox);
        assert_eq!(SimKind::Switch.face_style(), FaceStyle::Nintendo);
        assert_eq!(SimKind::PlayStation.face_style(), FaceStyle::PlayStation);
    }

    #[test]
    fn serde_uses_the_ui_spelling() {
        assert_eq!(
            serde_json::to_string(&SimKind::Switch).unwrap(),
            "\"switch\""
        );
        let parsed: SimKind = serde_json::from_str("\"playstation\"").unwrap();
        assert_eq!(parsed, SimKind::PlayStation);
    }
}
