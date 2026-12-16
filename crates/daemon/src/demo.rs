//! Synthetic controller stream for UI development without hardware.

use cool_gamepad_core::input::{
    FaceStyle, Pad, BTN_A, BTN_B, BTN_DPAD_UP, BTN_LEFT_SHOULDER, BTN_START, BTN_X, BTN_Y,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::state::SharedState;

pub fn run(shared: SharedState, stop: Arc<AtomicBool>) -> Result<(), String> {
    crate::platform::begin_high_res_timer();
    shared
        .lock()
        .unwrap()
        .on_connect("Demo Controller".to_string(), FaceStyle::Xbox);

    let start = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        let t = start.elapsed().as_secs_f32();
        // Alternate a pressed phase with an explicit "all released" phase so
        // combo capture behaves like a person tapping buttons, not a machine
        // that changes chords without ever letting go.
        let phase = ((t / 0.45) as usize) % 14;
        let pressed = phase % 2 == 0;
        let step = phase / 2;

        let mut pad = Pad {
            connected: true,
            lt: (((t * 3.1).sin() * 0.5 + 0.5) * 255.0) as u8,
            rt: (((t * 2.3).cos() * 0.5 + 0.5) * 255.0) as u8,
            lx: ((t * 1.3).sin() * 26000.0) as i16,
            ly: ((t * 1.7).cos() * 26000.0) as i16,
            rx: ((t * 0.9).sin() * 30000.0) as i16,
            ry: ((t * 1.1).cos() * 30000.0) as i16,
            ..Pad::default()
        };
        pad.buttons = if pressed {
            match step {
                0 => BTN_A,
                1 => BTN_B,
                2 => BTN_X,
                3 => BTN_Y,
                4 => BTN_LEFT_SHOULDER | BTN_DPAD_UP,
                5 => BTN_START,
                _ => 0,
            }
        } else {
            0
        };

        let mut state = shared.lock().unwrap();
        state.on_pad(pad, Instant::now());
        state.set_poll_hz(60);
        drop(state);

        std::thread::sleep(Duration::from_millis(16));
    }

    {
        let mut state = shared.lock().unwrap();
        state.on_disconnect();
        state.shutdown();
    }
    crate::platform::end_high_res_timer();
    Ok(())
}
