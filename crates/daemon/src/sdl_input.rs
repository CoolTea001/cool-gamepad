// SDL3 gamepad backend.
//
// Runs on the daemon's main thread (the thread that owns SDL on macOS) and
// feeds snapshots into the shared state. There is no window and no renderer.

use cool_gamepad_core::input::{
    FaceStyle, Pad, BTN_A, BTN_B, BTN_BACK, BTN_DPAD_DOWN, BTN_DPAD_LEFT, BTN_DPAD_RIGHT,
    BTN_DPAD_UP, BTN_LEFT_SHOULDER, BTN_LEFT_THUMB, BTN_RIGHT_SHOULDER, BTN_RIGHT_THUMB,
    BTN_START, BTN_X, BTN_Y,
};
use sdl3::event::Event;
use sdl3::gamepad::{Axis, Button, Gamepad, GamepadType};
use sdl3::joystick::JoystickId;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::state::SharedState;

pub fn run(shared: SharedState, stop: Arc<AtomicBool>) -> Result<(), String> {
    // A headless daemon never owns focus; without this hint SDL stops
    // delivering controller events whenever another window is active.
    sdl3::hint::set("SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS", "1");

    let sdl = sdl3::init().map_err(|e| format!("SDL init failed: {e}"))?;
    let gamepad = sdl
        .gamepad()
        .map_err(|e| format!("SDL gamepad init failed: {e}"))?;
    let mut pump = sdl
        .event_pump()
        .map_err(|e| format!("SDL events init failed: {e}"))?;

    let mut current: Option<(JoystickId, Gamepad)> = None;
    let mut ticks: u32 = 0;
    let mut rate_at = Instant::now();

    crate::platform::begin_high_res_timer();

    while !stop.load(Ordering::Relaxed) {
        for event in pump.poll_iter() {
            if let Event::GamepadRemoved { which, .. } = event {
                if current.as_ref().map(|(id, _)| *id) == Some(which) {
                    current = None;
                }
            }
        }

        if current.is_none() {
            if let Ok(ids) = gamepad.gamepads() {
                for id in ids {
                    if let Ok(pad) = gamepad.open(id) {
                        let name = pad
                            .name()
                            .unwrap_or_else(|| "Gamepad".to_string())
                            .trim_end_matches(" Controller")
                            .to_string();
                        let style = style_for(pad.r#type());
                        shared.lock().unwrap().on_connect(name, style);
                        current = Some((id, pad));
                        break;
                    }
                }
            }
            if current.is_none() {
                shared.lock().unwrap().on_disconnect();
                // A disconnect mid-chord must not leave keys down.
                std::thread::sleep(Duration::from_millis(300));
                continue;
            }
        }

        gamepad.update();

        let alive = current
            .as_ref()
            .map(|(_, pad)| pad.connected())
            .unwrap_or(false);
        if !alive {
            current = None;
            shared.lock().unwrap().on_disconnect();
            continue;
        }

        let pad = read_pad(&current.as_ref().unwrap().1);
        shared.lock().unwrap().on_pad(pad, Instant::now());
        ticks += 1;

        if rate_at.elapsed() >= Duration::from_secs(1) {
            let secs = rate_at.elapsed().as_secs_f32();
            let hz = (ticks as f32 / secs).round() as u32;
            shared.lock().unwrap().set_poll_hz(hz);
            ticks = 0;
            rate_at = Instant::now();
        }

        // 250 Hz: smooth enough for pointer emulation without measurable CPU.
        std::thread::sleep(Duration::from_millis(4));
    }

    {
        let mut state = shared.lock().unwrap();
        state.on_disconnect();
        state.shutdown();
    }
    crate::platform::end_high_res_timer();
    Ok(())
}

fn read_pad(gp: &Gamepad) -> Pad {
    let mut pad = Pad {
        connected: true,
        ..Pad::default()
    };

    // SDL3 names face buttons by position so the same mapping works for
    // Xbox (A/B/X/Y), PlayStation (cross/circle/square/triangle) and Switch.
    if gp.button(Button::South) {
        pad.buttons |= BTN_A;
    }
    if gp.button(Button::East) {
        pad.buttons |= BTN_B;
    }
    if gp.button(Button::West) {
        pad.buttons |= BTN_X;
    }
    if gp.button(Button::North) {
        pad.buttons |= BTN_Y;
    }
    if gp.button(Button::LeftShoulder) {
        pad.buttons |= BTN_LEFT_SHOULDER;
    }
    if gp.button(Button::RightShoulder) {
        pad.buttons |= BTN_RIGHT_SHOULDER;
    }
    if gp.button(Button::Back) {
        pad.buttons |= BTN_BACK;
    }
    if gp.button(Button::Start) {
        pad.buttons |= BTN_START;
    }
    if gp.button(Button::LeftStick) {
        pad.buttons |= BTN_LEFT_THUMB;
    }
    if gp.button(Button::RightStick) {
        pad.buttons |= BTN_RIGHT_THUMB;
    }
    if gp.button(Button::DPadUp) {
        pad.buttons |= BTN_DPAD_UP;
    }
    if gp.button(Button::DPadDown) {
        pad.buttons |= BTN_DPAD_DOWN;
    }
    if gp.button(Button::DPadLeft) {
        pad.buttons |= BTN_DPAD_LEFT;
    }
    if gp.button(Button::DPadRight) {
        pad.buttons |= BTN_DPAD_RIGHT;
    }

    pad.lx = gp.axis(Axis::LeftX);
    pad.ly = gp.axis(Axis::LeftY);
    pad.rx = gp.axis(Axis::RightX);
    pad.ry = gp.axis(Axis::RightY);
    pad.lt = trigger(gp.axis(Axis::TriggerLeft));
    pad.rt = trigger(gp.axis(Axis::TriggerRight));
    pad
}

fn trigger(value: i16) -> u8 {
    (value.max(0) as i32 / 128).min(255) as u8
}

/// Face-button labels follow the controller family: Xbox A/B/X/Y,
/// Nintendo B/A/Y/X, PlayStation ×/○/□/△.
fn style_for(kind: GamepadType) -> FaceStyle {
    match kind {
        GamepadType::NintendoSwitchPro
        | GamepadType::NintendoSwitchJoyconLeft
        | GamepadType::NintendoSwitchJoyconRight
        | GamepadType::NintendoSwitchJoyconPair => FaceStyle::Nintendo,
        GamepadType::PS3 | GamepadType::PS4 | GamepadType::PS5 => FaceStyle::PlayStation,
        _ => FaceStyle::Xbox,
    }
}

/// Diagnostic report for `--selftest`.
pub fn selftest_report() -> String {
    let mut out = String::new();
    out.push_str(&format!("sdl version: {}\n", sdl3::version::version()));

    let sdl = match sdl3::init() {
        Ok(sdl) => sdl,
        Err(e) => {
            out.push_str(&format!("sdl init: FAILED ({e})\n"));
            return out;
        }
    };
    let gamepad = match sdl.gamepad() {
        Ok(g) => g,
        Err(e) => {
            out.push_str(&format!("gamepad subsystem: FAILED ({e})\n"));
            return out;
        }
    };

    match gamepad.gamepads() {
        Ok(ids) => {
            out.push_str(&format!("gamepads: {}\n", ids.len()));
            for id in ids {
                let name = gamepad.name_for_id(id).unwrap_or_else(|_| "?".to_string());
                let kind = gamepad.type_for_id(id);
                let mapping = gamepad
                    .mapping_for_id(id)
                    .map(|m| m.split(',').next().unwrap_or("").to_string())
                    .unwrap_or_default();
                out.push_str(&format!(
                    "  {:?}  type={:?}  mapping={}\n",
                    name, kind, mapping
                ));
            }
        }
        Err(e) => out.push_str(&format!("gamepads: FAILED ({e})\n")),
    }
    out
}
