//! Runtime state owned by the headless daemon.
//!
//! The SDL loop and IPC connection threads all touch this state through one
//! mutex. Edits are applied here (never by the GUI directly), which keeps
//! config persistence, capture leases and key release ordering in one place.

use cool_gamepad_core::capture::ComboCapture;
use cool_gamepad_core::input::{button_label, buttons_label, FaceStyle, Pad, BUTTONS};
use cool_gamepad_core::mapping::{self, Config, Engine, Output, Source, Target, ToggleWatch};
use cool_gamepad_core::protocol::{
    BindingView, CaptureKind, CaptureView, LogRow, Snapshot, PROTOCOL_VERSION,
};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::config_store;
use crate::platform;

pub type SharedState = Arc<Mutex<DaemonState>>;

const CAPTURE_LEASE: Duration = Duration::from_secs(8);
const LOG_LIMIT: usize = 24;
const SNAPSHOT_LOGS: usize = 10;

struct CaptureState {
    kind: CaptureKind,
    combo: ComboCapture,
    captured: Option<u16>,
    /// Refreshed by GUI snapshot polls; lets a crashed GUI fall out of capture
    /// mode without leaving mapping suspended forever.
    last_seen: Instant,
}

pub struct DaemonState {
    config: Config,
    engine: Engine,
    prev_pad: Pad,
    pad: Pad,
    style: FaceStyle,
    device: Option<String>,
    poll_hz: u32,
    error: Option<String>,
    inject_blocked: bool,
    save_failed: bool,
    autostart: bool,
    config_path: String,
    log: VecDeque<LogRow>,
    press_at: HashMap<u16, Instant>,
    toggle_watch: ToggleWatch,
    toggle_flash: Option<(bool, Instant)>,
    capture: Option<CaptureState>,
    persist_writes: bool,
}

impl DaemonState {
    pub fn new(
        config: Config,
        config_path: String,
        autostart: bool,
        error: Option<String>,
    ) -> Self {
        let pad = Pad::default();
        Self {
            config,
            engine: Engine::new(),
            prev_pad: pad,
            pad,
            style: FaceStyle::Xbox,
            device: None,
            poll_hz: 0,
            error,
            inject_blocked: false,
            save_failed: false,
            autostart,
            config_path,
            log: VecDeque::new(),
            press_at: HashMap::new(),
            toggle_watch: ToggleWatch::new(),
            toggle_flash: None,
            capture: None,
            persist_writes: true,
        }
    }

    pub fn note(&mut self, label: &str, detail: impl Into<String>) {
        self.push_log(label, detail.into());
    }

    pub fn set_error(&mut self, error: Option<String>) {
        self.error = error;
    }

    pub fn set_poll_hz(&mut self, hz: u32) {
        self.poll_hz = hz;
    }

    pub fn on_connect(&mut self, device: String, style: FaceStyle) {
        self.device = Some(device.clone());
        self.style = style;
        self.push_log("CONTROLLER", format!("connected: {device}"));
    }

    /// The controller disappeared (or no controller is attached). Idempotent:
    /// safe to call from the idle loop every 300 ms.
    pub fn on_disconnect(&mut self) {
        let was_connected = self.pad.connected;
        let outputs = self.engine.release_all();
        self.inject_outputs(&outputs);
        self.toggle_watch.reset();
        if let Some(capture) = &mut self.capture {
            capture.combo = ComboCapture::new(0);
        }
        self.pad = Pad::default();
        self.prev_pad = Pad::default();
        self.device = None;
        self.poll_hz = 0;
        if was_connected {
            self.push_log("CONTROLLER", "disconnected");
        }
    }

    /// Called by the SDL/demo loop for every new snapshot.
    pub fn on_pad(&mut self, pad: Pad, now: Instant) {
        self.log_edges(&pad, now);
        self.prev_pad = pad;
        self.pad = pad;

        self.update_capture(pad.buttons, now);

        let mut toggled_save = false;
        let outputs = if self.capture.is_some() {
            self.toggle_watch.reset();
            self.engine.release_all()
        } else {
            if self
                .toggle_watch
                .feed(self.config.toggle_combo, self.pad.buttons, now)
            {
                let on = !self.config.enabled;
                self.config.set_enabled(on);
                self.toggle_flash = Some((on, now));
                self.push_log(
                    "MAPPING",
                    if on {
                        "on (hold 2 s)"
                    } else {
                        "off (hold 2 s)"
                    },
                );
                toggled_save = true;
            }
            self.engine.tick(&self.pad, &self.config, now)
        };
        self.inject_outputs(&outputs);

        if toggled_save {
            self.persist();
        }
    }

    /// Called once when the daemon is leaving.
    pub fn shutdown(&mut self) {
        self.capture = None;
        let outputs = self.engine.release_all();
        self.inject_outputs(&outputs);
        self.toggle_watch.reset();
    }

    // ------------------------------------------------------------ capture

    pub fn start_capture(&mut self, kind: CaptureKind, now: Instant) -> Result<(), String> {
        if let Some(capture) = &self.capture {
            if now.saturating_duration_since(capture.last_seen) <= CAPTURE_LEASE {
                return Err("A capture is already in progress".to_string());
            }
        }
        self.capture = None;

        // The daemon releases held keys immediately; the next tick keeps the
        // engine released for as long as capture is active.
        let outputs = self.engine.release_all();
        self.inject_outputs(&outputs);
        self.toggle_watch.reset();

        self.capture = Some(CaptureState {
            kind,
            combo: ComboCapture::new(self.pad.buttons),
            captured: None,
            last_seen: now,
        });
        Ok(())
    }

    pub fn cancel_capture(&mut self) {
        self.capture = None;
    }

    pub fn finish_binding(
        &mut self,
        source: Source,
        target: Target,
        now: Instant,
    ) -> Result<(), String> {
        self.validate_binding(source, &target)?;
        self.expire_capture(now);
        self.capture = None;
        self.config.set_binding(source, target);
        self.persist();
        Ok(())
    }

    pub fn finish_toggle(&mut self, combo: u16, now: Instant) -> Result<(), String> {
        if combo == 0 {
            return Err("A toggle gesture needs at least one button".to_string());
        }
        self.expire_capture(now);
        self.capture = None;
        self.config.set_toggle_combo(Some(combo));
        self.persist();
        Ok(())
    }

    // ----------------------------------------------------------- mutations

    pub fn set_enabled(&mut self, enabled: bool) {
        self.capture = None;
        self.config.set_enabled(enabled);
        self.persist();
    }

    pub fn set_binding(&mut self, source: Source, target: Target) -> Result<(), String> {
        self.validate_binding(source, &target)?;
        self.capture = None;
        self.config.set_binding(source, target);
        self.persist();
        Ok(())
    }

    pub fn remove_binding(&mut self, source: Source) {
        self.capture = None;
        self.config.remove_source(source);
        self.persist();
    }

    pub fn clear_bindings(&mut self) {
        self.capture = None;
        self.config.clear();
        self.persist();
    }

    pub fn set_toggle_combo(&mut self, combo: Option<u16>) {
        self.capture = None;
        self.config.set_toggle_combo(combo);
        self.persist();
    }

    pub fn set_autostart(&mut self, enabled: bool) -> Result<(), String> {
        platform::set_autostart(enabled).map_err(|error| error.to_string())?;
        self.autostart = platform::is_autostart_enabled();
        Ok(())
    }

    // ------------------------------------------------------------ snapshot

    /// Builds the IPC snapshot. Polling this while capture is active is what
    /// refreshes the capture lease; a GUI that closes or crashes stops polling
    /// and therefore releases mapping after `CAPTURE_LEASE`.
    pub fn snapshot(&mut self, now: Instant) -> Snapshot {
        let expired = self
            .capture
            .as_ref()
            .map(|capture| now.saturating_duration_since(capture.last_seen) > CAPTURE_LEASE)
            .unwrap_or(false);
        if expired {
            self.capture = None;
        } else if let Some(capture) = &mut self.capture {
            capture.last_seen = now;
        }

        let bindings = self
            .config
            .bindings
            .iter()
            .enumerate()
            .map(|(index, binding)| BindingView {
                index,
                source_label: mapping::source_label(binding.source, self.style),
                target_label: mapping::target_label(&binding.target),
                active: self.engine.is_active(index, now),
                source: binding.source,
                target: binding.target.clone(),
            })
            .collect();

        let capture = match &self.capture {
            Some(capture) => CaptureView {
                active: true,
                kind: Some(capture.kind),
                captured_buttons: capture.captured,
                captured_label: capture
                    .captured
                    .map(|mask| buttons_label(mask, self.style)),
            },
            None => CaptureView::default(),
        };

        let flash = self.toggle_flash.and_then(|(on, at)| {
            (now.saturating_duration_since(at) < Duration::from_millis(1800)).then_some(on)
        });

        Snapshot {
            protocol: PROTOCOL_VERSION,
            daemon_version: env!("CARGO_PKG_VERSION").to_string(),
            platform: platform::NAME.to_string(),
            pad: self.pad,
            device: self.device.clone(),
            style: self.style,
            poll_hz: self.poll_hz,
            error: self.error.clone(),
            enabled: self.config.enabled,
            toggle_combo: self.config.toggle_combo,
            toggle_combo_label: self
                .config
                .toggle_combo
                .map(|mask| buttons_label(mask, self.style)),
            bindings,
            capture,
            inject_blocked: self.inject_blocked,
            save_failed: self.save_failed,
            autostart: self.autostart,
            config_path: self.config_path.clone(),
            log: self.log.iter().take(SNAPSHOT_LOGS).cloned().collect(),
            flash,
        }
    }

    // ----------------------------------------------------------- internals

    fn validate_binding(&self, source: Source, target: &Target) -> Result<(), String> {
        if matches!(source, Source::Buttons { mask: 0 }) {
            return Err("A button combination cannot be empty".to_string());
        }
        match target {
            Target::Keys { keys } => {
                if keys.is_empty() {
                    return Err("Choose at least one keyboard key".to_string());
                }
                if keys.len() > 8 {
                    return Err("A mapping can send at most 8 keys".to_string());
                }
                for key in keys {
                    if !platform::is_key_supported(*key) {
                        return Err(format!(
                            "The keyboard key '{}' is not supported by this platform yet",
                            key.label()
                        ));
                    }
                }
            }
            Target::MouseMove => {
                if source != Source::RightStick {
                    return Err("Mouse Move can only be driven by the right stick".to_string());
                }
            }
            Target::WheelUp | Target::WheelDown | Target::Mouse { .. } => {}
        }
        Ok(())
    }

    fn update_capture(&mut self, buttons: u16, now: Instant) {
        let expired = self
            .capture
            .as_ref()
            .map(|capture| now.saturating_duration_since(capture.last_seen) > CAPTURE_LEASE)
            .unwrap_or(false);
        if expired {
            self.capture = None;
            return;
        }
        if let Some(capture) = &mut self.capture {
            if capture.captured.is_none() {
                if let Some(mask) = capture.combo.feed(buttons) {
                    capture.captured = Some(mask);
                }
            }
        }
    }

    fn expire_capture(&mut self, now: Instant) {
        let expired = self
            .capture
            .as_ref()
            .map(|capture| now.saturating_duration_since(capture.last_seen) > CAPTURE_LEASE)
            .unwrap_or(false);
        if expired {
            self.capture = None;
        }
    }

    fn log_edges(&mut self, next: &Pad, now: Instant) {
        let changed = self.prev_pad.buttons ^ next.buttons;
        if changed == 0 {
            return;
        }
        for &(bit, _) in BUTTONS {
            if changed & bit == 0 {
                continue;
            }
            let label = button_label(self.style, bit).unwrap_or("Button");
            if next.buttons & bit != 0 {
                self.press_at.insert(bit, now);
                self.push_log(label, "down");
            } else {
                let duration = self
                    .press_at
                    .remove(&bit)
                    .map(|at| now.saturating_duration_since(at))
                    .unwrap_or_default();
                self.push_log(label, format!("up  ({} ms)", duration.as_millis()));
            }
        }
    }

    fn push_log(&mut self, label: &str, detail: impl Into<String>) {
        self.log.push_front(LogRow {
            at_ms: now_ms(),
            label: label.to_string(),
            detail: detail.into(),
        });
        while self.log.len() > LOG_LIMIT {
            self.log.pop_back();
        }
    }

    fn inject_outputs(&mut self, outputs: &[Output]) {
        if outputs.is_empty() {
            return;
        }
        if platform::inject(outputs) {
            self.inject_blocked = false;
        } else {
            self.inject_blocked = true;
        }
    }

    fn persist(&mut self) {
        if !self.persist_writes {
            self.save_failed = false;
            return;
        }
        match config_store::save(&self.config) {
            Ok(path) => {
                self.config_path = path.display().to_string();
                self.save_failed = false;
            }
            Err(error) => {
                self.save_failed = true;
                self.push_log("CONFIG", format!("save failed: {error}"));
            }
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cool_gamepad_core::input::BTN_A;
    use cool_gamepad_core::keys::KeyCode;

    fn state() -> DaemonState {
        let mut state = DaemonState::new(Config::default(), String::new(), false, None);
        state.persist_writes = false;
        state
    }

    #[test]
    fn snapshot_reports_captured_gamepad_combo() {
        let mut state = state();
        let now = Instant::now();
        state.on_connect("Test Pad".to_string(), FaceStyle::Xbox);
        state.on_pad(
            Pad {
                connected: true,
                ..Pad::default()
            },
            now,
        );
        state.start_capture(CaptureKind::Binding, now).unwrap();

        state.on_pad(
            Pad {
                connected: true,
                buttons: BTN_A,
                ..Pad::default()
            },
            now + Duration::from_millis(16),
        );
        state.on_pad(
            Pad {
                connected: true,
                ..Pad::default()
            },
            now + Duration::from_millis(32),
        );

        let snapshot = state.snapshot(now + Duration::from_millis(40));
        assert!(snapshot.capture.active);
        assert_eq!(snapshot.capture.captured_buttons, Some(BTN_A));
        assert_eq!(snapshot.capture.captured_label.as_deref(), Some("A"));
    }

    #[test]
    fn capture_lease_expires_without_gui_polls() {
        let mut state = state();
        let now = Instant::now();
        state.start_capture(CaptureKind::Binding, now).unwrap();
        assert!(state.capture.is_some());
        // No snapshot() calls in the meantime: the next pad tick expires it.
        state.on_pad(
            Pad {
                connected: true,
                ..Pad::default()
            },
            now + CAPTURE_LEASE + Duration::from_secs(1),
        );
        assert!(state.capture.is_none());
    }

    #[test]
    fn finish_binding_applies_and_validates() {
        let mut state = state();
        let now = Instant::now();
        let err = state
            .finish_binding(
                Source::Buttons { mask: BTN_A },
                Target::MouseMove,
                now,
            )
            .unwrap_err();
        assert!(err.contains("right stick"));
        state
            .finish_binding(
                Source::Buttons { mask: BTN_A },
                Target::Keys {
                    keys: vec![KeyCode::Space],
                },
                now,
            )
            .unwrap();
        assert_eq!(state.config.bindings.len(), 1);
    }
}
