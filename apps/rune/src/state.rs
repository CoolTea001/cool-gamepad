//! Mutable application state.
//!
//! One lock protects the config, the mapping engine and the pad snapshot. The
//! controller thread ticks through this state, command handlers mutate it, and
//! the tray reads it for its labels. Keeping it in one place is what makes
//! "the window is a view" true: closing the window does not stop mapping,
//! because mapping never lived in the window.

use cool_gamepad_core::capture::ComboCapture;
use cool_gamepad_core::input::{button_label, buttons_label, Pad, BUTTONS};
use cool_gamepad_core::mapping::{
    self, output_label, Config, Engine, Output, Source, Target, ToggleWatch,
};
use cool_gamepad_core::sim::{SimPad, SimStick, SimTrigger};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::config_store;
use crate::injector::Injector;

const LOG_LIMIT: usize = 40;
const SNAPSHOT_LOGS: usize = 10;
/// How long the "mapping toggled by gesture" flag stays in the snapshot.
const FLASH: Duration = Duration::from_millis(1800);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureKind {
    Binding,
    Toggle,
}

#[derive(Clone, Debug, Serialize)]
pub struct LogRow {
    /// Milliseconds since the Unix epoch; the window formats local time.
    pub at_ms: u64,
    pub label: String,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct BindingView {
    pub index: usize,
    pub source: Source,
    pub source_label: String,
    pub target: Target,
    pub target_label: String,
    pub active: bool,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct CaptureView {
    pub active: bool,
    pub kind: Option<CaptureKind>,
    pub captured_buttons: Option<u16>,
    pub captured_label: Option<String>,
}

/// What the test page sees of the virtual controller.
#[derive(Clone, Debug, Default, Serialize)]
pub struct SimView {
    /// True while the virtual pad stands in for hardware.
    pub active: bool,
    pub buttons: u16,
    pub lt: u8,
    pub rt: u8,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
    /// Engine output seen since the last snapshot, newest first.
    pub outputs: Vec<SimOutput>,
    /// Binding indexes that just fired, as the mapping list numbers them.
    /// Lets the test page highlight the hit row.
    pub hit: Vec<usize>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SimOutput {
    pub at_ms: u64,
    pub label: String,
}

/// Everything the window needs for one repaint.
#[derive(Clone, Debug, Serialize)]
pub struct Snapshot {
    pub version: String,
    pub platform: String,
    pub pad: Pad,
    pub device: Option<String>,
    pub poll_hz: u32,
    pub error: Option<String>,
    pub enabled: bool,
    pub toggle_combo: Option<u16>,
    pub toggle_combo_label: Option<String>,
    pub bindings: Vec<BindingView>,
    pub capture: CaptureView,
    pub sim: SimView,
    pub inject_blocked: bool,
    pub inject_error: Option<String>,
    pub inject_available: bool,
    pub save_failed: bool,
    pub autostart: bool,
    pub config_path: String,
    pub log: Vec<LogRow>,
    pub flash: Option<bool>,
}

struct CaptureState {
    kind: CaptureKind,
    combo: ComboCapture,
    captured: Option<u16>,
}

/// The virtual controller the test page drives. While `pad.on` is true it
/// takes the place of the hardware pad and its outputs are observed instead of
/// injected: the test page must not press keys in whatever window happens to
/// have focus.
#[derive(Clone, Debug, Default)]
struct SimState {
    pad: SimPad,
    /// Recent engine output, newest last, for the test page's readout.
    trace: VecDeque<SimOutput>,
    /// Rising-edge detection for the trace, so a held button does not fill it.
    prev_pad: Pad,
    /// Binding indexes that fired on the last change.
    hit: Vec<usize>,
}

/// How many engine outputs the test page keeps. Analog input emits one line
/// per tick, so this is a short rolling window, not a transcript.
const SIM_TRACE_LIMIT: usize = 24;

pub struct AppState {
    config: Config,
    engine: Engine,
    prev_pad: Pad,
    pad: Pad,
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
    sim: SimState,
    persist_writes: bool,
}

impl AppState {
    pub fn new(
        config: Config,
        config_path: String,
        autostart: bool,
        error: Option<String>,
    ) -> Self {
        Self {
            config,
            engine: Engine::new(),
            prev_pad: Pad::default(),
            pad: Pad::default(),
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
            sim: SimState::default(),
            persist_writes: true,
        }
    }

    pub fn note(&mut self, label: &str, detail: impl Into<String>) {
        self.push_log(label, detail.into());
    }

    pub fn set_error(&mut self, error: Option<String>) {
        if self.error != error {
            self.error = error;
        }
    }

    pub fn set_poll_hz(&mut self, hz: u32) {
        if self.poll_hz != hz {
            self.poll_hz = hz;
        }
    }

    pub fn on_connect(&mut self, device: String) {
        self.device = Some(device.clone());
        self.push_log("CONTROLLER", format!("connected: {device}"));
    }

    /// The controller disappeared (or none is attached). Idempotent.
    pub fn on_disconnect(&mut self, injector: &Injector) {
        let was_connected = self.pad.connected || self.device.is_some();
        let outputs = self.engine.release_all();
        injector.inject(&outputs);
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

    /// Called by the controller thread for every new snapshot.
    pub fn on_pad(&mut self, pad: Pad, now: Instant, injector: &Injector) {
        self.tick_pad(pad, now, Some(injector));
    }

    /// Feeds a pad snapshot from the virtual controller. The engine runs
    /// exactly as it does for hardware, but the outputs are recorded for the
    /// test page instead of being injected into the OS.
    pub fn on_sim_pad(&mut self, pad: Pad, now: Instant) {
        self.tick_pad(pad, now, None);
    }

    /// `sink` is `Some` for hardware (inject), `None` for the virtual pad
    /// (observe only).
    fn tick_pad(&mut self, pad: Pad, now: Instant, sink: Option<&Injector>) {
        self.log_edges(&pad, now);
        self.prev_pad = pad;
        self.pad = pad;

        self.update_capture(pad.buttons);

        let mut toggled = false;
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
                toggled = true;
            }
            self.engine.tick(&self.pad, &self.config, now)
        };

        if !outputs.is_empty() {
            match sink {
                Some(injector) => self.inject_blocked = !injector.inject(&outputs),
                None => self.record_sim_output(&outputs, now),
            }
        } else if sink.is_none() && pad.buttons != self.sim.prev_pad.buttons {
            // A press that the engine had nothing to say about still deserves
            // a clean trace on the test page.
            self.sim.hit.clear();
        }
        if sink.is_none() {
            self.sim.prev_pad = pad;
        }
        if toggled {
            self.persist();
        }
    }

    /// Called once when the app is leaving.
    pub fn shutdown(&mut self, injector: &Injector) {
        self.capture = None;
        let outputs = self.engine.release_all();
        injector.inject(&outputs);
        self.toggle_watch.reset();
    }

    // ------------------------------------------------------------ capture

    pub fn start_capture(&mut self, kind: CaptureKind, injector: &Injector) -> Result<(), String> {
        if self.capture.is_some() {
            return Err("A capture is already in progress".to_string());
        }
        // Release held keys immediately; every tick keeps the engine released
        // while capture is active, so the wizard's chord cannot fire mapping.
        let outputs = self.engine.release_all();
        injector.inject(&outputs);
        self.toggle_watch.reset();

        self.capture = Some(CaptureState {
            kind,
            combo: ComboCapture::new(self.pad.buttons),
            captured: None,
        });
        Ok(())
    }

    pub fn cancel_capture(&mut self) {
        if self.capture.take().is_some() {}
    }

    /// Leaving capture mode must be safe from any path (window closed, mapping
    /// paused, app quitting), so it is a plain method rather than something
    /// the UI has to remember to call.
    pub fn finish_binding(&mut self, source: Source, target: Target) -> Result<(), String> {
        self.validate_binding(source, &target)?;
        self.capture = None;
        self.config.set_binding(source, target);
        self.persist();
        Ok(())
    }

    pub fn finish_toggle(&mut self, combo: u16) -> Result<(), String> {
        if combo == 0 {
            return Err("A toggle gesture needs at least one button".to_string());
        }
        self.capture = None;
        self.config.set_toggle_combo(Some(combo));
        self.persist();
        Ok(())
    }

    // --------------------------------------------------------- simulation

    /// Turns the virtual controller on or off. Switching it off releases
    /// everything it was holding, exactly like unplugging hardware.
    pub fn sim_connect(&mut self) -> Result<(), String> {
        let was_on = self.sim.pad.on;
        self.sim.pad = self.sim.pad.connect();
        self.sim.trace.clear();
        self.sim.hit.clear();
        if !was_on {
            self.device = Some("Xbox Virtual Controller".to_string());
            self.push_log("SIM", "virtual pad connected: Xbox Virtual Controller");
        }
        // A wizard opened before the pad arrived must not treat the pad's
        // resting state as a chord, so the baseline restarts with it.
        if let Some(capture) = &mut self.capture {
            capture.combo = ComboCapture::new(0);
        }
        // Feed one resting frame so the engine starts from a clean baseline.
        self.on_sim_pad(self.sim.pad.pad(), Instant::now());
        Ok(())
    }

    /// Disconnects the virtual pad and hands control back to real hardware.
    pub fn sim_disconnect(&mut self) {
        if !self.sim.pad.on {
            return;
        }
        // Release with the pad still marked connected so the engine walks its
        // own release path; then stop presenting it.
        let outputs = self.engine.release_all();
        if !outputs.is_empty() {
            self.record_sim_output(&outputs, Instant::now());
        }
        self.toggle_watch.reset();
        if let Some(capture) = &mut self.capture {
            capture.combo = ComboCapture::new(0);
        }
        self.sim.pad = self.sim.pad.release();
        self.sim.hit.clear();
        self.pad = Pad::default();
        self.prev_pad = Pad::default();
        self.device = None;
        self.poll_hz = 0;
        self.push_log("SIM", "virtual pad disconnected");
    }

    /// Sets one button bit on the virtual pad and lets the engine see it.
    pub fn sim_button(&mut self, bit: u16, down: bool, now: Instant) -> Result<(), String> {
        self.edit_sim(now, |pad| pad.set_button(bit, down))
    }

    /// Replaces the whole button mask (used by keyboard shortcuts and by
    /// "release all").
    pub fn sim_buttons(&mut self, mask: u16, now: Instant) -> Result<(), String> {
        self.edit_sim(now, |pad| pad.with_buttons(mask))
    }

    pub fn sim_trigger(
        &mut self,
        trigger: SimTrigger,
        value: u8,
        now: Instant,
    ) -> Result<(), String> {
        self.edit_sim(now, |pad| pad.set_trigger(trigger, value))
    }

    pub fn sim_stick(
        &mut self,
        stick: SimStick,
        x: i16,
        y: i16,
        now: Instant,
    ) -> Result<(), String> {
        self.edit_sim(now, |pad| pad.set_stick(stick, x, y))
    }

    /// Releases every simulated button, trigger and stick without disconnecting.
    pub fn sim_release_all(&mut self, now: Instant) -> Result<(), String> {
        if !self.sim.pad.on {
            return Ok(());
        }
        self.sim.pad = self.sim.pad.rest();
        self.on_sim_pad(self.sim.pad.pad(), now);
        Ok(())
    }

    /// Current virtual pad, for the controller thread's loop decision.
    pub fn sim_pad(&self) -> SimPad {
        self.sim.pad
    }

    /// Re-feeds the virtual pad to the engine. Called on a steady tick while
    /// the test page has it connected, which is what makes held sticks and
    /// triggers produce continuous pointer/wheel motion.
    pub fn tick_sim(&mut self, now: Instant) {
        if !self.sim.pad.on {
            return;
        }
        self.on_sim_pad(self.sim.pad.pad(), now);
    }

    /// Shared guard + apply + feed for every virtual-pad mutation.
    fn edit_sim(
        &mut self,
        now: Instant,
        edit: impl FnOnce(SimPad) -> SimPad,
    ) -> Result<(), String> {
        if !self.sim.pad.on {
            return Err("模拟手柄尚未连接。".to_string());
        }
        self.sim.pad = edit(self.sim.pad);
        self.on_sim_pad(self.sim.pad.pad(), now);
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

    pub fn set_autostart_enabled(&mut self, enabled: bool) -> Result<(), String> {
        crate::autostart::set(enabled)?;
        self.autostart = crate::autostart::is_enabled();
        Ok(())
    }

    /// Tests drive the state machine directly; they must not touch the real
    /// configuration file on the developer's machine.
    pub fn disable_persist(&mut self) {
        self.persist_writes = false;
    }

    pub fn set_autostart_state(&mut self, enabled: bool) {
        self.autostart = enabled;
    }

    pub fn enabled(&self) -> bool {
        self.config.enabled
    }

    // ------------------------------------------------------------ snapshot

    pub fn snapshot(&self, now: Instant, injector: &Injector) -> Snapshot {
        let mut bindings = Vec::with_capacity(self.config.bindings.len());
        for (index, binding) in self.config.bindings.iter().enumerate() {
            bindings.push(BindingView {
                index,
                source_label: mapping::source_label(binding.source),
                target_label: mapping::target_label(&binding.target),
                active: self.engine.is_active(index, now),
                source: binding.source,
                target: binding.target.clone(),
            });
        }

        let capture = match &self.capture {
            Some(capture) => CaptureView {
                active: true,
                kind: Some(capture.kind),
                captured_buttons: capture.captured,
                captured_label: capture.captured.map(buttons_label),
            },
            None => CaptureView::default(),
        };

        let flash = self
            .toggle_flash
            .and_then(|(on, at)| (now.saturating_duration_since(at) < FLASH).then_some(on));

        let sim = SimView {
            active: self.sim.pad.on,
            buttons: self.sim.pad.buttons,
            lt: self.sim.pad.lt,
            rt: self.sim.pad.rt,
            lx: self.sim.pad.lx,
            ly: self.sim.pad.ly,
            rx: self.sim.pad.rx,
            ry: self.sim.pad.ry,
            outputs: self.sim.trace.iter().rev().cloned().collect(),
            hit: self.sim.hit.clone(),
        };

        Snapshot {
            version: env!("CARGO_PKG_VERSION").to_string(),
            platform: crate::PLATFORM.to_string(),
            pad: self.pad,
            device: self.device.clone(),
            poll_hz: self.poll_hz,
            error: self.error.clone(),
            enabled: self.config.enabled,
            toggle_combo: self.config.toggle_combo,
            toggle_combo_label: self.config.toggle_combo.map(buttons_label),
            bindings,
            capture,
            sim,
            inject_blocked: self.inject_blocked,
            inject_error: injector.last_error(),
            inject_available: injector.available(),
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
                    if key.native().is_none() {
                        return Err(format!(
                            "The key '{}' does not exist on this platform",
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

    fn update_capture(&mut self, buttons: u16) {
        if let Some(capture) = &mut self.capture {
            if capture.captured.is_none() {
                if let Some(mask) = capture.combo.feed(buttons) {
                    capture.captured = Some(mask);
                }
            }
        }
    }

    /// Records what the engine emitted for the virtual pad. This is the
    /// simulation's answer to injection: the test page reads the same output
    /// list the injector would have received.
    fn record_sim_output(&mut self, outputs: &[Output], now: Instant) {
        let at_ms = now_ms();
        for output in outputs {
            self.sim.trace.push_back(SimOutput {
                at_ms,
                label: output_label(output),
            });
        }
        while self.sim.trace.len() > SIM_TRACE_LIMIT {
            self.sim.trace.pop_front();
        }

        // Which bindings caused this? A binding counts as hit when its source
        // is currently satisfied; that is what the mapping list highlights.
        self.sim.hit.clear();
        for (index, binding) in self.config.bindings.iter().enumerate() {
            let satisfied = match binding.source {
                Source::Buttons { mask } => mask != 0 && self.pad.buttons & mask == mask,
                Source::Lt => self.pad.lt > 0,
                Source::Rt => self.pad.rt > 0,
                Source::RightStick => self.pad.rx != 0 || self.pad.ry != 0,
            };
            if satisfied {
                self.sim.hit.push(index);
            }
        }
        // `now` is only needed for the trace timestamp.
        let _ = now;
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
            let label = button_label(bit).unwrap_or("Button");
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

/// State and injector travel together: every caller that may inject needs
/// both, and they must never be locked in opposite orders. Going through
/// `with` keeps the two in one critical section.
pub struct SharedState {
    state: Mutex<AppState>,
    injector: Injector,
    /// Bumped after every exclusive state access so the UI's `poll` can notice
    /// controller-thread changes without serialising the whole snapshot.
    revision: AtomicU64,
    /// A waker handed over by Rune; used to ask the UI for a new frame.
    ui_waker: Mutex<Option<rune::Waker>>,
    ui_visible: AtomicBool,
    last_wake_ms: AtomicU64,
}

pub type Shared = Arc<SharedState>;

impl SharedState {
    pub fn new(state: AppState) -> Shared {
        Arc::new(Self {
            state: Mutex::new(state),
            injector: Injector::new(),
            revision: AtomicU64::new(1),
            ui_waker: Mutex::new(None),
            ui_visible: AtomicBool::new(false),
            last_wake_ms: AtomicU64::new(0),
        })
    }

    /// Builds the shared handle around an already-constructed state, for tests
    /// that need to disable persistence first.
    pub fn from_state(state: AppState) -> Shared {
        Self::new(state)
    }

    fn guard(&self) -> MutexGuard<'_, AppState> {
        // A panic while holding the lock must not take the mapper down: the
        // config and the engine are plain data with no cross-guarantees.
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Runs `f` with exclusive access to the state and the injector.
    pub fn with<R>(&self, f: impl FnOnce(&mut AppState, &Injector) -> R) -> R {
        let result = {
            let mut guard = self.guard();
            f(&mut guard, &self.injector)
        };
        self.revision.fetch_add(1, Ordering::Relaxed);
        self.wake_if_visible();
        result
    }

    pub fn snapshot(&self, now: Instant) -> Snapshot {
        // Deliberately not `with`: reading a snapshot must not count as a
        // change or wake the UI into an endless render loop.
        let state = self.guard();
        state.snapshot(now, &self.injector)
    }

    pub fn revision(&self) -> u64 {
        self.revision.load(Ordering::Relaxed)
    }

    /// Installs the waker owned by the Rune host's setup hook.
    pub fn install_waker(&self, waker: rune::Waker) {
        if let Ok(mut guard) = self.ui_waker.lock() {
            *guard = Some(waker);
        }
    }

    /// A hidden window does not need animation-rate wakeups from the pad thread.
    pub fn set_ui_visible(&self, visible: bool) {
        self.ui_visible.store(visible, Ordering::Relaxed);
        if visible {
            // Let any state change that happened while hidden be noticed now.
            self.last_wake_ms.store(0, Ordering::Relaxed);
        }
    }

    fn wake_if_visible(&self) {
        if !self.ui_visible.load(Ordering::Relaxed) {
            return;
        }
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let last = self.last_wake_ms.load(Ordering::Relaxed);
        if now_ms.saturating_sub(last) < 30 {
            return;
        }
        self.last_wake_ms.store(now_ms, Ordering::Relaxed);
        let waker = self.ui_waker.lock().ok().and_then(|guard| guard.clone());
        if let Some(waker) = waker {
            waker();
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

    fn state() -> AppState {
        let mut state = AppState::new(Config::default(), String::new(), false, None);
        state.persist_writes = false;
        state
    }

    fn injector() -> Injector {
        Injector::default()
    }

    #[test]
    fn snapshot_reports_captured_gamepad_combo() {
        let injector = injector();
        let mut state = state();
        let now = Instant::now();
        state.on_connect("Test Pad".to_string());
        state.on_pad(
            Pad {
                connected: true,
                ..Pad::default()
            },
            now,
            &injector,
        );
        state
            .start_capture(CaptureKind::Binding, &injector)
            .unwrap();

        state.on_pad(
            Pad {
                connected: true,
                buttons: BTN_A,
                ..Pad::default()
            },
            now + Duration::from_millis(16),
            &injector,
        );
        state.on_pad(
            Pad {
                connected: true,
                ..Pad::default()
            },
            now + Duration::from_millis(32),
            &injector,
        );

        let snapshot = state.snapshot(now + Duration::from_millis(40), &injector);
        assert!(snapshot.capture.active);
        assert_eq!(snapshot.capture.captured_buttons, Some(BTN_A));
        assert_eq!(snapshot.capture.captured_label.as_deref(), Some("A"));
    }

    #[test]
    fn finishing_a_binding_leaves_capture_mode() {
        let injector = injector();
        let mut state = state();
        state
            .start_capture(CaptureKind::Binding, &injector)
            .unwrap();
        state
            .finish_binding(
                Source::Buttons { mask: BTN_A },
                Target::Keys {
                    keys: vec![KeyCode::Space],
                },
            )
            .unwrap();
        assert!(state.capture.is_none());
        assert_eq!(state.config.bindings.len(), 1);
    }

    #[test]
    fn a_binding_rejects_mouse_move_from_a_button() {
        let mut state = state();
        let err = state
            .finish_binding(Source::Buttons { mask: BTN_A }, Target::MouseMove)
            .unwrap_err();
        assert!(err.contains("right stick"));
    }

    #[test]
    fn clearing_bindings_empties_the_list() {
        let mut state = state();
        state
            .finish_binding(
                Source::Buttons { mask: BTN_A },
                Target::Keys {
                    keys: vec![KeyCode::Space],
                },
            )
            .unwrap();
        state.clear_bindings();
        assert_eq!(state.config.bindings.len(), 0);
    }
}
