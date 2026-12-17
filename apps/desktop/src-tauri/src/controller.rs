//! Controller input thread.
//!
//! `gilrs` owns discovery and hotplug on all three platforms and ships the SDL
//! controller database, so a pad's buttons and axes mean the same thing
//! whether it arrived over XInput/WGI, IOKit HID or evdev.
//!
//! The loop blocks instead of polling at a fixed rate. Idle cost is one
//! wake-up per `IDLE_WAKEUP` plus one per queued event; the pad is re-read at
//! `POLL_INTERVAL` only while it is actually being used, because analog stick
//! travel produces continuous deltas that an edge-driven loop alone cannot turn
//! into smooth pointer motion.

use cool_gamepad_core::input::{
    FaceStyle, Pad, BTN_A, BTN_B, BTN_BACK, BTN_DPAD_DOWN, BTN_DPAD_LEFT, BTN_DPAD_RIGHT,
    BTN_DPAD_UP, BTN_LEFT_SHOULDER, BTN_LEFT_THUMB, BTN_RIGHT_SHOULDER, BTN_RIGHT_THUMB,
    BTN_START, BTN_X, BTN_Y,
};
use gilrs::{Axis, Button, EventType, GamepadId, Gilrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::state::Shared;

/// How often the pad is re-read while it is in use. 250 Hz keeps pointer
/// emulation smooth; at rest the loop sleeps instead.
const POLL_INTERVAL: Duration = Duration::from_millis(4);
/// Longest an idle thread sleeps before it looks for a pad again.
const IDLE_WAKEUP: Duration = Duration::from_millis(250);
/// Stick deflection below this counts as "at rest" for the idle decision.
const STICK_REST: i16 = 2000;
/// How often the virtual pad is re-fed while the test page has it connected.
/// Analog input needs a steady tick to move a pointer; a fixed short sleep is
/// cheaper to reason about than a second wake-up channel, and the wait is
/// still hundreds of milliseconds when the virtual pad is idle.
const SIM_TICK: Duration = Duration::from_millis(8);
const SIM_IDLE_TICK: Duration = Duration::from_millis(40);

pub fn run(shared: Shared, stop: Arc<AtomicBool>) {
    let mut gilrs = match Gilrs::new() {
        Ok(gilrs) => gilrs,
        Err(error) => {
            shared.with(|state, _| {
                state.set_error(Some(format!(
                    "Could not start the controller backend: {error}"
                )));
            });
            return;
        }
    };

    let mut current: Option<GamepadId> = None;
    let mut ticks: u32 = 0;
    let mut rate_at = Instant::now();
    let mut next_read = Instant::now();
    let mut sim_on = false;

    while !stop.load(Ordering::Relaxed) {
        // The virtual pad owns the loop while the test page is using it. Real
        // hardware is ignored (and its connection kept in `current`) so a pad
        // plugged in during a test cannot fight the simulated one.
        let now = Instant::now();
        let sim = shared.with(|state, _| state.sim_pad());
        if sim.on {
            sim_on = true;
            shared.with(|state, _| state.tick_sim(now));
            ticks += 1;
            let idle = sim.buttons == 0
                && sim.lt == 0
                && sim.rt == 0
                && sim.lx.abs() < STICK_REST
                && sim.ly.abs() < STICK_REST
                && sim.rx.abs() < STICK_REST
                && sim.ry.abs() < STICK_REST;
            std::thread::sleep(if idle { SIM_IDLE_TICK } else { SIM_TICK });
            report_rate(&shared, &mut ticks, &mut rate_at);
            continue;
        } else if sim_on {
            // The test page disconnected: hand the pad back to hardware.
            sim_on = false;
            current = current.filter(|id| gilrs.gamepad(*id).is_connected());
            next_read = Instant::now();
        }

        let mut saw_event = false;
        while let Some(event) = gilrs.next_event() {
            saw_event = true;
            if let EventType::Disconnected = event.event {
                if current == Some(event.id) {
                    current = None;
                    shared.with(|state, injector| state.on_disconnect(injector));
                }
            }
        }

        if current.map(|id| !gilrs.gamepad(id).is_connected()) == Some(true) {
            current = None;
            shared.with(|state, injector| state.on_disconnect(injector));
        }

        if current.is_none() {
            match pick_pad(&gilrs) {
                Some(id) => {
                    let name = gilrs.gamepad(id).name().to_string();
                    let style = style_for(&gilrs, id);
                    shared.with(|state, _| state.on_connect(name, style));
                    current = Some(id);
                    next_read = Instant::now();
                }
                None => {
                    // Nothing attached: block until the backend reports a
                    // device, rather than spinning on the queue.
                    shared.with(|state, injector| state.on_disconnect(injector));
                    if !saw_event {
                        gilrs.next_event_blocking(Some(IDLE_WAKEUP));
                    }
                    continue;
                }
            }
        }

        let Some(id) = current else {
            continue;
        };
        let now = Instant::now();

        if now >= next_read {
            let pad = read_pad(&gilrs, id);
            let idle = is_idle(&pad);
            shared.with(|state, injector| state.on_pad(pad, now, injector));
            ticks += 1;

            if idle {
                next_read = now + IDLE_WAKEUP;
                if !saw_event {
                    gilrs.next_event_blocking(Some(IDLE_WAKEUP));
                }
            } else {
                next_read = now + POLL_INTERVAL;
                std::thread::sleep(POLL_INTERVAL);
            }
        } else if !saw_event {
            // No event queued and no read due: sleep until whichever is first.
            let wait = next_read.saturating_duration_since(Instant::now());
            if !wait.is_zero() {
                gilrs.next_event_blocking(Some(wait));
            }
        }

        report_rate(&shared, &mut ticks, &mut rate_at);
    }

    shared.with(|state, injector| {
        state.on_disconnect(injector);
        state.shutdown(injector);
    });
}

fn report_rate(shared: &Shared, ticks: &mut u32, rate_at: &mut Instant) {
    if rate_at.elapsed() >= Duration::from_secs(1) {
        let secs = rate_at.elapsed().as_secs_f32();
        let hz = (*ticks as f32 / secs).round() as u32;
        shared.with(|state, _| state.set_poll_hz(hz));
        *ticks = 0;
        *rate_at = Instant::now();
    }
}

/// First connected pad, preferring one the mapping database recognises.
fn pick_pad(gilrs: &Gilrs) -> Option<GamepadId> {
    let mut fallback = None;
    for (id, pad) in gilrs.gamepads() {
        if pad.is_connected() {
            if pad.map_name().is_some() {
                return Some(id);
            }
            fallback.get_or_insert(id);
        }
    }
    fallback
}

fn is_idle(pad: &Pad) -> bool {
    pad.buttons == 0
        && pad.lt == 0
        && pad.rt == 0
        && pad.lx.abs() < STICK_REST
        && pad.ly.abs() < STICK_REST
        && pad.rx.abs() < STICK_REST
        && pad.ry.abs() < STICK_REST
}

fn read_pad(gilrs: &Gilrs, id: GamepadId) -> Pad {
    let pad = gilrs.gamepad(id);
    let mut out = Pad {
        connected: true,
        ..Pad::default()
    };

    // gilrs names the face buttons by position (South/East/West/North), so one
    // mapping covers Xbox (A/B/X/Y), PlayStation (×/○/□/△) and Switch.
    for &(bit, button) in BUTTON_MAP {
        if pad.is_pressed(button) {
            out.buttons |= bit;
        }
    }

    out.lx = to_i16(pad.value(Axis::LeftStickX));
    out.ly = to_i16(pad.value(Axis::LeftStickY));
    out.rx = to_i16(pad.value(Axis::RightStickX));
    out.ry = to_i16(pad.value(Axis::RightStickY));
    out.lt = trigger(pad.value(Axis::LeftZ));
    out.rt = trigger(pad.value(Axis::RightZ));
    out
}

const BUTTON_MAP: &[(u16, Button)] = &[
    (BTN_A, Button::South),
    (BTN_B, Button::East),
    (BTN_X, Button::West),
    (BTN_Y, Button::North),
    // SDL and gilrs call the bumpers "triggers" and the analog triggers
    // "trigger2"; map them onto the physical shoulder/trigger positions.
    (BTN_LEFT_SHOULDER, Button::LeftTrigger),
    (BTN_RIGHT_SHOULDER, Button::RightTrigger),
    (BTN_BACK, Button::Select),
    (BTN_START, Button::Start),
    (BTN_LEFT_THUMB, Button::LeftThumb),
    (BTN_RIGHT_THUMB, Button::RightThumb),
    (BTN_DPAD_UP, Button::DPadUp),
    (BTN_DPAD_DOWN, Button::DPadDown),
    (BTN_DPAD_LEFT, Button::DPadLeft),
    (BTN_DPAD_RIGHT, Button::DPadRight),
];

/// gilrs axes are -1.0..=1.0 with Y pointing down, which is exactly what the
/// mapping engine expects.
fn to_i16(value: f32) -> i16 {
    (value.clamp(-1.0, 1.0) * 32767.0) as i16
}

fn trigger(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0) as u8
}

/// Face-button labels follow the controller family: Xbox A/B/X/Y,
/// Nintendo B/A/Y/X, PlayStation ×/○/□/△.
fn style_for(gilrs: &Gilrs, id: GamepadId) -> FaceStyle {
    let pad = gilrs.gamepad(id);
    let name = pad.name().to_ascii_lowercase();
    if name.contains("nintendo")
        || name.contains("switch")
        || name.contains("joy-con")
        || pad.vendor_id() == Some(0x057E)
    {
        FaceStyle::Nintendo
    } else if name.contains("playstation")
        || name.contains("dualshock")
        || name.contains("dualsense")
        || name.contains("sony")
        || pad.vendor_id() == Some(0x054C)
    {
        FaceStyle::PlayStation
    } else {
        FaceStyle::Xbox
    }
}

/// Diagnostic report for `--selftest`.
pub fn selftest_report() -> String {
    let mut out = String::new();
    match Gilrs::new() {
        Ok(gilrs) => {
            let pads: Vec<_> = gilrs.gamepads().collect();
            out.push_str(&format!("gamepads: {}\n", pads.len()));
            for (id, pad) in pads {
                out.push_str(&format!(
                    "  {:?}  name={}  mapped={}  connected={}\n",
                    id,
                    pad.name(),
                    pad.map_name().is_some(),
                    pad.is_connected()
                ));
            }
        }
        Err(error) => out.push_str(&format!("gamepad backend: FAILED ({error})\n")),
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triggers_scale_to_a_byte() {
        assert_eq!(trigger(0.0), 0);
        assert_eq!(trigger(1.0), 255);
        assert_eq!(trigger(-3.0), 0);
    }

    #[test]
    fn stick_values_are_clamped() {
        assert_eq!(to_i16(1.0), 32767);
        assert_eq!(to_i16(-1.0), -32767);
        assert_eq!(to_i16(4.0), 32767);
    }

    #[test]
    fn a_resting_pad_is_idle() {
        let pad = Pad {
            connected: true,
            lx: 300,
            ..Pad::default()
        };
        assert!(is_idle(&pad));
        let pressed = Pad {
            connected: true,
            buttons: BTN_A,
            ..Pad::default()
        };
        assert!(!is_idle(&pressed));
    }
}
