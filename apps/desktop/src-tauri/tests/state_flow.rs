//! End-to-end exercise of the state machine behind the window, the tray and
//! the input thread. No window, no controller and no OS injection: this drives
//! the same `AppState` methods the Tauri commands call, in the order a user
//! would trigger them.

use cool_gamepad_core::input::{FaceStyle, Pad, BTN_A, BTN_B, BTN_BACK, BTN_START};
use cool_gamepad_core::keys::KeyCode;
use cool_gamepad_core::mapping::{Config, Source, Target};
use cool_gamepad_core::sim::{SimKind, SimTrigger};
use cool_gamepad::state::{AppState, CaptureKind, Shared};
use std::time::{Duration, Instant};

fn shared(config: Config) -> Shared {
    let mut state = AppState::new(config, String::new(), false, None);
    // Tests must never write to the user's real config directory.
    state.disable_persist();
    cool_gamepad::state::SharedState::from_state(state)
}

/// A connected pad at rest, so the engine ticks against something realistic.
fn resting_pad() -> Pad {
    Pad {
        connected: true,
        ..Pad::default()
    }
}

#[test]
fn a_new_install_has_no_bindings_and_is_enabled() {
    let shared = shared(Config::default());
    let snapshot = shared.snapshot(Instant::now());
    assert!(snapshot.enabled);
    assert!(snapshot.bindings.is_empty());
    assert!(snapshot.capture.kind.is_none());
}

#[test]
fn the_full_capture_flow_adds_a_binding() {
    let shared = shared(Config::default());
    let now = Instant::now();

    shared.with(|state, injector| {
        state.on_connect("Test Pad".into(), cool_gamepad_core::input::FaceStyle::Xbox);
        state.on_pad(resting_pad(), now, injector);

        // The window opens the wizard.
        state.start_capture(CaptureKind::Binding, injector).unwrap();
        assert!(state.snapshot(now, injector).capture.active);

        // The user presses A and lets go: the chord locks in on release.
        state.on_pad(
            Pad {
                buttons: BTN_A,
                ..resting_pad()
            },
            now + Duration::from_millis(16),
            injector,
        );
        state.on_pad(resting_pad(), now + Duration::from_millis(32), injector);
        let snapshot = state.snapshot(now + Duration::from_millis(40), injector);
        assert_eq!(snapshot.capture.captured_buttons, Some(BTN_A));
        assert_eq!(snapshot.capture.captured_label.as_deref(), Some("A"));

        // The window confirms the target and the binding is stored.
        state
            .finish_binding(
                Source::Buttons { mask: BTN_A },
                Target::Keys {
                    keys: vec![KeyCode::ControlLeft, KeyCode::KeyK],
                },
            )
            .unwrap();

        let snapshot = state.snapshot(now + Duration::from_millis(48), injector);
        assert!(!snapshot.capture.active, "finishing must leave capture mode");
        assert_eq!(snapshot.bindings.len(), 1);
        assert_eq!(snapshot.bindings[0].source_label, "A");
        assert_eq!(snapshot.bindings[0].target_label, "Left Ctrl + K");
    });
}

#[test]
fn mapping_runs_without_the_window_polling() {
    // The window is only a view: after the GUI stops asking for snapshots the
    // engine must still emit output. Nothing here polls.
    let mut config = Config::default();
    config.set_binding(
        Source::Buttons { mask: BTN_A },
        Target::Keys {
            keys: vec![KeyCode::Space],
        },
    );
    let shared = shared(config);
    let now = Instant::now();

    shared.with(|state, injector| {
        state.on_connect("Test Pad".into(), cool_gamepad_core::input::FaceStyle::Xbox);
        state.on_pad(resting_pad(), now, injector);
    });

    // Press A. The engine records the press even though nobody is looking.
    shared.with(|state, injector| {
        state.on_pad(
            Pad {
                buttons: BTN_A,
                ..resting_pad()
            },
            now + Duration::from_millis(16),
            injector,
        );
    });

    let snapshot = shared.snapshot(now + Duration::from_millis(20));
    assert!(
        snapshot.bindings[0].active,
        "a held binding reports active without a window"
    );
}

#[test]
fn a_capture_left_open_does_not_leak_into_the_next_one() {
    let shared = shared(Config::default());
    let now = Instant::now();

    shared.with(|state, injector| {
        state.start_capture(CaptureKind::Binding, injector).unwrap();
        // Starting a second capture while one is running is a user error, and
        // the window shows the message rather than silently switching mode.
        let error = state
            .start_capture(CaptureKind::Toggle, injector)
            .unwrap_err();
        assert!(error.contains("already"));

        // Closing the window cancels; a following capture must start clean.
        state.cancel_capture();
        assert!(!state.snapshot(now, injector).capture.active);
        state.start_capture(CaptureKind::Toggle, injector).unwrap();
        assert!(state.snapshot(now, injector).capture.active);
    });
}

#[test]
fn the_toggle_gesture_can_pause_and_resume_mapping() {
    let mut config = Config::default();
    config.set_toggle_combo(Some(BTN_START | BTN_B));
    let shared = shared(config);
    let now = Instant::now();

    shared.with(|state, injector| {
        state.on_connect("Test Pad".into(), cool_gamepad_core::input::FaceStyle::Xbox);
        // Release first so the gesture is armed.
        state.on_pad(resting_pad(), now, injector);
        // Hold the combo past the two second threshold.
        for step in 1..=30 {
            state.on_pad(
                Pad {
                    buttons: BTN_START | BTN_B,
                    ..resting_pad()
                },
                now + Duration::from_millis(step * 100),
                injector,
            );
        }
    });

    let snapshot = shared.snapshot(now + Duration::from_secs(4));
    assert!(!snapshot.enabled, "the hold gesture must pause mapping");
}

#[test]
fn a_binding_the_platform_cannot_inject_is_rejected() {
    let shared = shared(Config::default());
    shared.with(|state, _| {
        // Mouse Move from a button is nonsense regardless of platform.
        let error = state
            .set_binding(Source::Buttons { mask: BTN_A }, Target::MouseMove)
            .unwrap_err();
        assert!(error.contains("right stick"), "got: {error}");
    });
}

#[test]
fn clearing_bindings_empties_the_window_and_keeps_the_config_valid() {
    let mut config = Config::default();
    config.set_binding(Source::RightStick, Target::MouseMove);
    let shared = shared(config);

    shared.with(|state, injector| {
        state.clear_bindings();
        assert!(state.snapshot(Instant::now(), injector).bindings.is_empty());
    });
}

// ---------------------------------------------------------------- simulation

#[test]
fn the_virtual_pad_drives_the_same_engine_as_hardware() {
    let mut config = Config::default();
    config.set_binding(
        Source::Buttons { mask: BTN_A },
        Target::Keys {
            keys: vec![KeyCode::Space],
        },
    );
    let shared = shared(config);
    let now = Instant::now();

    shared.with(|state, _| {
        state.sim_connect(SimKind::Xbox).unwrap();
        assert!(state.sim_pad().on);
    });

    let snapshot = shared.snapshot(now);
    assert!(snapshot.sim.active);
    assert!(snapshot.pad.connected, "the engine must see a connected pad");
    assert_eq!(snapshot.device.as_deref(), Some("Xbox Virtual Controller"));

    shared.with(|state, _| {
        state.sim_button(BTN_A, true, Instant::now()).unwrap();
    });

    let snapshot = shared.snapshot(Instant::now());
    assert_eq!(snapshot.pad.buttons, BTN_A);
    assert!(
        snapshot.sim.outputs.iter().any(|o| o.label == "down Space"),
        "engine output must be recorded, got {:?}",
        snapshot.sim.outputs
    );
    assert!(snapshot.bindings[0].active, "the binding row must light up");
    assert_eq!(snapshot.sim.hit, vec![0]);
}

#[test]
fn a_virtual_button_release_releases_the_mapped_key() {
    let mut config = Config::default();
    config.set_binding(
        Source::Buttons { mask: BTN_B },
        Target::Keys {
            keys: vec![KeyCode::KeyK],
        },
    );
    let shared = shared(config);

    shared.with(|state, _| {
        state.sim_connect(SimKind::PlayStation).unwrap();
        state.sim_button(BTN_B, true, Instant::now()).unwrap();
        state.sim_button(BTN_B, false, Instant::now()).unwrap();
    });

    let labels: Vec<String> = shared
        .snapshot(Instant::now())
        .sim
        .outputs
        .into_iter()
        .map(|row| row.label)
        .collect();
    assert!(labels.contains(&"down K".to_string()), "got {labels:?}");
    assert!(labels.contains(&"up K".to_string()), "got {labels:?}");
}

#[test]
fn switching_the_virtual_pad_off_releases_everything() {
    let mut config = Config::default();
    config.set_binding(
        Source::Buttons { mask: BTN_A },
        Target::Keys {
            keys: vec![KeyCode::Space],
        },
    );
    let shared = shared(config);

    shared.with(|state, _| {
        state.sim_connect(SimKind::Switch).unwrap();
        state.sim_button(BTN_A, true, Instant::now()).unwrap();
        state.sim_disconnect();
    });

    let snapshot = shared.snapshot(Instant::now());
    assert!(!snapshot.sim.active);
    assert!(!snapshot.pad.connected);
    assert_eq!(snapshot.pad.buttons, 0);
    assert!(
        snapshot.sim.outputs.iter().any(|o| o.label == "up Space"),
        "disconnecting must release the held key, got {:?}",
        snapshot.sim.outputs
    );
}

#[test]
fn the_virtual_pad_is_ignored_until_it_is_connected() {
    let shared = shared(Config::default());
    shared.with(|state, _| {
        let error = state
            .sim_button(BTN_A, true, Instant::now())
            .unwrap_err();
        assert!(error.contains("尚未连接"), "got: {error}");
    });
}

#[test]
fn the_virtual_pad_feeds_the_capture_wizard() {
    let shared = shared(Config::default());
    let now = Instant::now();

    shared.with(|state, injector| {
        state.sim_connect(SimKind::Xbox).unwrap();
        state.start_capture(CaptureKind::Binding, injector).unwrap();
        state.sim_button(BTN_A | BTN_B, true, now).unwrap();
        state.sim_button(BTN_A | BTN_B, false, now).unwrap();
    });

    let snapshot = shared.snapshot(Instant::now());
    assert!(snapshot.capture.active);
    assert_eq!(snapshot.capture.captured_buttons, Some(BTN_A | BTN_B));
    assert_eq!(snapshot.capture.captured_label.as_deref(), Some("A + B"));
}

#[test]
fn a_held_virtual_trigger_keeps_emitting_wheel_output() {
    let mut config = Config::default();
    config.set_binding(Source::Lt, Target::WheelDown);
    let shared = shared(config);
    let start = Instant::now();

    shared.with(|state, _| {
        state.sim_connect(SimKind::Xbox).unwrap();
        state.sim_trigger(SimTrigger::Lt, 255, start).unwrap();
        // The controller thread re-feeds the pad on a timer; emulate a few
        // ticks so the wheel accumulator passes a whole notch.
        for step in 1..=40 {
            state.tick_sim(start + Duration::from_millis(step * 8));
        }
    });

    let snapshot = shared.snapshot(start + Duration::from_millis(400));
    assert_eq!(snapshot.pad.lt, 255);
    assert!(
        snapshot.sim.outputs.iter().any(|o| o.label.starts_with("wheel ")),
        "a held trigger must scroll, got {:?}",
        snapshot.sim.outputs
    );
}

#[test]
fn the_virtual_pad_can_flip_the_mapping_gesture() {
    let mut config = Config::default();
    config.set_toggle_combo(Some(BTN_START | BTN_BACK));
    let shared = shared(config);
    let start = Instant::now();

    shared.with(|state, _| {
        state.sim_connect(SimKind::Xbox).unwrap();
        state.sim_button(BTN_START | BTN_BACK, true, start).unwrap();
        for step in 1..=30 {
            state.sim_button(
                BTN_START | BTN_BACK,
                true,
                start + Duration::from_millis(step * 100),
            )
            .unwrap();
        }
    });

    assert!(
        !shared.snapshot(start + Duration::from_secs(4)).enabled,
        "holding the combo on the virtual pad must pause mapping"
    );
}

#[test]
fn connecting_a_different_family_while_connected_is_rejected() {
    let shared = shared(Config::default());
    shared.with(|state, _| {
        state.sim_connect(SimKind::Xbox).unwrap();
        let error = state.sim_connect(SimKind::Switch).unwrap_err();
        assert!(error.contains("切换"), "got: {error}");
        // Disconnecting first is the supported path.
        state.sim_disconnect();
        state.sim_connect(SimKind::Switch).unwrap();
        assert_eq!(state.sim_pad().kind, SimKind::Switch);
    });
}

#[test]
fn the_virtual_pad_reports_its_family_face_labels() {
    let shared = shared(Config::default());
    shared.with(|state, _| {
        state.sim_connect(SimKind::Switch).unwrap();
        state.sim_button(BTN_A, true, Instant::now()).unwrap();
    });
    let snapshot = shared.snapshot(Instant::now());
    assert_eq!(snapshot.style, FaceStyle::Nintendo);
    assert_eq!(snapshot.bindings.len(), 0);
    assert!(
        snapshot.log.iter().any(|row| row.label == "B"),
        "a Switch pad prints the south button as B, got {:?}",
        snapshot.log
    );
}

#[test]
fn a_capture_started_before_the_virtual_pad_connects_still_works() {
    // Opening the wizard with no controller attached, then plugging the pad
    // in, must not leave the wizard waiting forever or capture a phantom chord.
    let shared = shared(Config::default());
    let now = Instant::now();

    shared.with(|state, injector| {
        state.start_capture(CaptureKind::Binding, injector).unwrap();
        state.sim_connect(SimKind::Xbox).unwrap();
        assert!(state.snapshot(now, injector).capture.active);
        state.sim_button(BTN_A, true, now).unwrap();
        state.sim_button(BTN_A, false, now).unwrap();
    });

    let snapshot = shared.snapshot(Instant::now());
    assert_eq!(snapshot.capture.captured_buttons, Some(BTN_A));
    assert_eq!(snapshot.capture.captured_label.as_deref(), Some("A"));
}

#[test]
fn the_virtual_pad_reports_real_engine_output_with_timestamps() {
    let mut config = Config::default();
    config.set_binding(
        Source::Buttons { mask: BTN_A },
        Target::Keys {
            keys: vec![KeyCode::Space],
        },
    );
    let shared = shared(config);

    shared.with(|state, _| {
        state.sim_connect(SimKind::Xbox).unwrap();
        state.sim_button(BTN_A, true, Instant::now()).unwrap();
    });

    let snapshot = shared.snapshot(Instant::now());
    let output = snapshot
        .sim
        .outputs
        .first()
        .expect("a recorded output is required");
    assert_eq!(output.label, "down Space");
    assert!(output.at_ms > 0, "outputs carry a timestamp for the readout");
}

#[test]
fn disconnecting_the_virtual_pad_restores_the_hardware_face_style() {
    let shared = shared(Config::default());
    shared.with(|state, _| {
        state.sim_connect(SimKind::PlayStation).unwrap();
        assert_eq!(state.sim_pad().kind, SimKind::PlayStation);
        state.sim_disconnect();
    });

    let snapshot = shared.snapshot(Instant::now());
    assert_eq!(snapshot.style, FaceStyle::Xbox);
    assert!(snapshot.device.is_none());
    assert!(!snapshot.sim.active);
}
