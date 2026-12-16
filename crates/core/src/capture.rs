//! Gamepad chord capture.
//!
//! The daemon runs this while the GUI's capture wizard is open. Buttons that
//! were already held when capture started are ignored until they are released
//! once, so opening the wizard with a finger on A never binds A immediately.

use crate::input::{BTN_A, BTN_B};

#[derive(Clone, Debug, Default)]
pub struct ComboCapture {
    pub baseline: u16,
    pub held: u16,
    pub max: u16,
}

impl ComboCapture {
    pub fn new(baseline: u16) -> Self {
        Self {
            baseline,
            held: 0,
            max: 0,
        }
    }

    /// Feeds one pad snapshot. Returns the combo mask once everything that
    /// was pressed has been released.
    pub fn feed(&mut self, buttons: u16) -> Option<u16> {
        self.baseline &= buttons;
        let held = buttons & !self.baseline;
        self.held = held;
        if held != 0 {
            self.max |= held;
        }
        if held == 0 && self.max != 0 {
            let mask = self.max;
            self.max = 0;
            return Some(mask);
        }
        None
    }
}

pub fn selftest_report() -> String {
    let mut out = String::from("\n-- capture wizard --\n");
    let mut failures = 0;

    let mut combo = ComboCapture::new(0);
    let none_while_held = combo.feed(BTN_A).is_none()
        && combo.feed(BTN_A | BTN_B).is_none()
        && combo.held == BTN_A | BTN_B;
    let finished = combo.feed(0);
    let combo_ok = none_while_held && finished == Some(BTN_A | BTN_B);
    if combo_ok {
        out.push_str("PASS  button combo locks in on release\n");
    } else {
        failures += 1;
        out.push_str(&format!(
            "FAIL  button combo (held={:#06X}, finished={finished:?})\n",
            combo.held
        ));
    }

    let mut baseline = ComboCapture::new(BTN_A);
    let ignored = baseline.feed(BTN_A).is_none() && baseline.feed(0).is_none() && baseline.max == 0;
    let capture_b = baseline.feed(BTN_B).is_none() && baseline.held == BTN_B;
    let finished = baseline.feed(0);
    let baseline_ok = ignored && capture_b && finished == Some(BTN_B);
    if baseline_ok {
        out.push_str("PASS  pre-held buttons are ignored until released\n");
    } else {
        failures += 1;
        out.push_str(&format!(
            "FAIL  pre-held button handling (finished={finished:?})\n"
        ));
    }

    out.push_str(&format!("2 capture checks, {failures} failure(s)\n"));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combo_locks_in_on_release() {
        let mut capture = ComboCapture::new(0);
        assert_eq!(capture.feed(BTN_A), None);
        assert_eq!(capture.feed(BTN_A | BTN_B), None);
        assert_eq!(capture.feed(0), Some(BTN_A | BTN_B));
    }

    #[test]
    fn preheld_buttons_are_ignored() {
        let mut capture = ComboCapture::new(BTN_A);
        assert_eq!(capture.feed(BTN_A), None);
        assert_eq!(capture.feed(0), None);
        assert_eq!(capture.feed(BTN_B), None);
        assert_eq!(capture.feed(0), Some(BTN_B));
    }
}
