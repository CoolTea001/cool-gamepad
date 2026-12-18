// Gamepad -> keyboard / mouse mapping engine.
//
// Design notes
// ------------
// * `Config` is plain data and lives behind the app's state lock; the GUI
//   edits it through commands. Every edit bumps `generation`, which tells the
//   engine to release anything it is holding before it resizes.
// * `Engine::tick` is pure with respect to the OS: it consumes a `Pad`
//   snapshot and returns a list of `Output`s. The app decides how to inject
//   them, which keeps the edge/analog logic testable without a controller.
// * Keys are reference counted, so two bindings that emit the same key cannot
//   release it from under each other.

use crate::input::{buttons_label, Pad, BTN_A, BTN_B};
use crate::keys::KeyCode;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub const WHEEL_DELTA: i32 = 120;

/// How far the right stick has to move before the pointer starts moving.
const STICK_DEADZONE: f32 = 0.16;
/// Pointer speed at full stick deflection, in pixels per second.
const POINTER_SPEED: f32 = 1400.0;

// ---------------------------------------------------------------- sources

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Source {
    /// One or more controller buttons. The binding is active while every
    /// button in the mask is held.
    Buttons { mask: u16 },
    RightStick,
    Lt,
    Rt,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

impl MouseButton {
    pub fn index(self) -> usize {
        match self {
            MouseButton::Left => 0,
            MouseButton::Right => 1,
            MouseButton::Middle => 2,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Target {
    /// Keyboard chord, sent in the order the user pressed the keys.
    Keys { keys: Vec<KeyCode> },
    MouseMove,
    WheelUp,
    WheelDown,
    Mouse { button: MouseButton },
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Binding {
    pub source: Source,
    pub target: Target,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub enabled: bool,
    /// Gamepad button combo that toggles mapping when held for 2 seconds.
    pub toggle_combo: Option<u16>,
    pub bindings: Vec<Binding>,
    /// Bumped on every edit so the engine can release held outputs before it
    /// applies the new rules.
    pub generation: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            toggle_combo: None,
            bindings: Vec::new(),
            generation: 1,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct ConfigFile {
    version: u32,
    #[serde(default = "default_enabled")]
    enabled: bool,
    #[serde(default)]
    toggle_combo: Option<u16>,
    #[serde(default)]
    bindings: Vec<Binding>,
    /// Written briefly by the unfinished multi-profile build. Read back as
    /// the first profile's single binding list and saved as v2 again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    profiles: Vec<StoredProfile>,
}

#[derive(Serialize, Deserialize)]
struct StoredProfile {
    #[serde(default)]
    bindings: Vec<Binding>,
}

fn default_enabled() -> bool {
    true
}

impl Config {
    fn touch(&mut self) {
        self.generation = self.generation.wrapping_add(1).max(1);
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        if self.enabled != enabled {
            self.enabled = enabled;
            self.touch();
        }
    }

    pub fn set_toggle_combo(&mut self, combo: Option<u16>) {
        let combo = combo.filter(|mask| *mask != 0);
        if self.toggle_combo != combo {
            self.toggle_combo = combo;
            self.touch();
        }
    }

    pub fn binding_index(&self, source: Source) -> Option<usize> {
        self.bindings.iter().position(|b| b.source == source)
    }

    /// Adds a binding, or updates the existing binding for the same source.
    /// Returns true when an existing binding was replaced.
    pub fn set_binding(&mut self, source: Source, target: Target) -> bool {
        let target = normalize_target(target);
        if let Some(b) = self.bindings.iter_mut().find(|b| b.source == source) {
            if b.target != target {
                b.target = target;
                self.touch();
            }
            return true;
        }
        self.bindings.push(Binding { source, target });
        self.touch();
        false
    }

    pub fn remove(&mut self, index: usize) {
        if index < self.bindings.len() {
            self.bindings.remove(index);
            self.touch();
        }
    }

    /// Removes the binding for a controller source. Returns true if found.
    pub fn remove_source(&mut self, source: Source) -> bool {
        if let Some(index) = self.binding_index(source) {
            self.bindings.remove(index);
            self.touch();
            true
        } else {
            false
        }
    }

    pub fn clear(&mut self) {
        if !self.bindings.is_empty() {
            self.bindings.clear();
            self.touch();
        }
    }

    // ---- persistence -----------------------------------------------------

    pub fn to_json(&self) -> String {
        let file = ConfigFile {
            version: 2,
            enabled: self.enabled,
            toggle_combo: self.toggle_combo,
            bindings: self.bindings.clone(),
            profiles: Vec::new(),
        };
        serde_json::to_string_pretty(&file).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn from_json(text: &str) -> Result<Config, String> {
        let text = text.trim_start_matches('\u{feff}');
        let file: ConfigFile =
            serde_json::from_str(text).map_err(|e| format!("invalid config JSON: {e}"))?;
        let bindings = match file.version {
            2 => file.bindings,
            // Collapse the short-lived multi-profile format back to the one
            // scheme the app now saves: the first (default) profile wins.
            3 => file
                .profiles
                .into_iter()
                .next()
                .map(|profile| profile.bindings)
                .unwrap_or_default(),
            version => {
                return Err(format!("unsupported config version {version} (expected 2)"));
            }
        };
        let mut config = Config {
            enabled: file.enabled,
            toggle_combo: file.toggle_combo.filter(|mask| *mask != 0),
            bindings: Vec::new(),
            generation: 1,
        };
        for binding in bindings {
            if matches!(binding.source, Source::Buttons { mask: 0 }) {
                continue;
            }
            let Target::Keys { keys } = &binding.target else {
                config.set_binding(binding.source, binding.target);
                continue;
            };
            if keys.is_empty() {
                continue;
            }
            config.set_binding(binding.source, binding.target);
        }
        config.touch();
        Ok(config)
    }
}

fn normalize_target(target: Target) -> Target {
    match target {
        Target::Keys { keys } => {
            let mut unique: Vec<KeyCode> = Vec::new();
            for key in keys {
                if !unique.contains(&key) {
                    unique.push(key);
                }
                if unique.len() == 8 {
                    break;
                }
            }
            Target::Keys { keys: unique }
        }
        other => other,
    }
}

// ---------------------------------------------------------------- labels

/// How long the configured combo must be held to flip mapping on/off.
pub const TOGGLE_HOLD: Duration = Duration::from_secs(2);

/// Watches the "hold for 2 s" gesture. It deliberately ignores a combo that
/// is already held when the app starts (or when the combo is first set): the
/// user must release it once, then hold it for the full duration. After firing
/// it will not fire again until the combo is released.
#[derive(Clone, Debug, Default)]
pub struct ToggleWatch {
    combo: Option<u16>,
    armed: bool,
    since: Option<Instant>,
    fired: bool,
}

impl ToggleWatch {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn feed(&mut self, combo: Option<u16>, buttons: u16, now: Instant) -> bool {
        let combo = combo.filter(|mask| *mask != 0);
        if combo != self.combo {
            self.combo = combo;
            self.armed = false;
            self.since = None;
            self.fired = false;
        }

        let Some(mask) = combo else {
            self.armed = false;
            self.since = None;
            self.fired = false;
            return false;
        };

        if buttons & mask != mask {
            // Released (or part of the combo is up) — next press is armed.
            self.armed = true;
            self.since = None;
            self.fired = false;
            return false;
        }

        if !self.armed || self.fired {
            return false;
        }

        let started = *self.since.get_or_insert(now);
        if now.saturating_duration_since(started) >= TOGGLE_HOLD {
            self.since = None;
            self.fired = true;
            return true;
        }
        false
    }
}

/// Human readable source, e.g. `LB + X`, `Right Stick`, `LT`.
pub fn source_label(source: Source) -> String {
    match source {
        Source::Buttons { mask } => buttons_label(mask),
        Source::RightStick => "Right Stick".to_string(),
        Source::Lt => "LT".to_string(),
        Source::Rt => "RT".to_string(),
    }
}

pub fn target_label(target: &Target) -> String {
    match target {
        Target::Keys { keys } => {
            if keys.is_empty() {
                "None".to_string()
            } else {
                keys.iter()
                    .map(|key| key.label())
                    .collect::<Vec<_>>()
                    .join(" + ")
            }
        }
        Target::MouseMove => "Mouse Move".to_string(),
        Target::WheelUp => "Wheel Up".to_string(),
        Target::WheelDown => "Wheel Down".to_string(),
        Target::Mouse { button } => match button {
            MouseButton::Left => "Left Click".to_string(),
            MouseButton::Right => "Right Click".to_string(),
            MouseButton::Middle => "Middle Click".to_string(),
        },
    }
}

// ---------------------------------------------------------------- engine

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Output {
    Key { key: KeyCode, down: bool },
    MouseButton { button: MouseButton, down: bool },
    MouseMove { dx: i32, dy: i32 },
    Wheel { delta: i32 },
}

#[derive(Clone, Default)]
struct State {
    pressed: bool,
    target: Option<Target>,
    accum: f32,
    mx: f32,
    my: f32,
    activity: Option<Instant>,
}

pub struct Engine {
    generation: u64,
    states: Vec<State>,
    last: Option<Instant>,
    key_counts: HashMap<KeyCode, u16>,
    key_order: Vec<KeyCode>,
    mouse_counts: [u8; 3],
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    pub fn new() -> Self {
        Self {
            generation: 0,
            states: Vec::new(),
            last: None,
            key_counts: HashMap::new(),
            key_order: Vec::new(),
            mouse_counts: [0; 3],
        }
    }

    /// True while a press-style binding is held, or briefly after an analog
    /// binding produced output (so the UI can flash the row).
    pub fn is_active(&self, index: usize, now: Instant) -> bool {
        self.states
            .get(index)
            .map(|s| {
                s.pressed
                    || s.activity
                        .map(|t| now.saturating_duration_since(t) < Duration::from_millis(160))
                        .unwrap_or(false)
            })
            .unwrap_or(false)
    }

    /// Feeds one gamepad snapshot through the mapping rules.
    pub fn tick(&mut self, pad: &Pad, config: &Config, now: Instant) -> Vec<Output> {
        let mut out = Vec::new();

        if self.generation != config.generation || self.states.len() != config.bindings.len() {
            self.release_all_into(&mut out);
            self.states.clear();
            self.states.resize(config.bindings.len(), State::default());
            self.generation = config.generation;
            self.last = None;
        }

        if !config.enabled || !pad.connected {
            self.release_all_into(&mut out);
            self.last = None;
            return out;
        }

        let dt = match self.last {
            Some(prev) => now.saturating_duration_since(prev).as_secs_f32().min(0.05),
            None => 1.0 / 125.0,
        };
        self.last = Some(now);

        for i in 0..config.bindings.len() {
            let binding = &config.bindings[i];
            let level = level(binding.source, pad);

            match &binding.target {
                Target::MouseMove => {
                    if binding.source != Source::RightStick {
                        continue;
                    }
                    let (dx, dy) = stick_delta(pad.rx, pad.ry, dt);
                    let (emit_x, emit_y) = {
                        let st = &mut self.states[i];
                        st.mx += dx;
                        st.my += dy;
                        let ex = st.mx.trunc();
                        let ey = st.my.trunc();
                        st.mx -= ex;
                        st.my -= ey;
                        (ex as i32, ey as i32)
                    };
                    if emit_x != 0 || emit_y != 0 {
                        self.states[i].activity = Some(now);
                        out.push(Output::MouseMove {
                            dx: emit_x,
                            dy: emit_y,
                        });
                    }
                }
                Target::WheelUp | Target::WheelDown => {
                    if level <= 0.15 {
                        self.states[i].accum = 0.0;
                        continue;
                    }
                    // Slow and precise near the trigger's dead zone, fast at
                    // full pull: 6 to 36 wheel notches per second.
                    let ticks = {
                        let st = &mut self.states[i];
                        st.accum += (6.0 + 30.0 * level * level) * dt;
                        let whole = st.accum.floor();
                        st.accum -= whole;
                        whole as i32
                    };
                    if ticks > 0 {
                        self.states[i].activity = Some(now);
                        let delta = WHEEL_DELTA
                            * ticks
                            * if matches!(binding.target, Target::WheelUp) {
                                1
                            } else {
                                -1
                            };
                        out.push(Output::Wheel { delta });
                    }
                }
                target @ (Target::Keys { .. } | Target::Mouse { .. }) => {
                    let on = level >= threshold(binding.source);
                    let turn_on = {
                        let st = &mut self.states[i];
                        if on && !st.pressed {
                            st.pressed = true;
                            st.target = Some(target.clone());
                            st.activity = Some(now);
                            true
                        } else {
                            false
                        }
                    };
                    if turn_on {
                        self.press(target, &mut out);
                    } else if !on && self.states[i].pressed {
                        self.states[i].pressed = false;
                        if let Some(target) = self.states[i].target.take() {
                            self.release(&target, &mut out);
                        }
                    }
                }
            }
        }

        out
    }

    /// Releases every held key / button. Called when mapping is disabled,
    /// when the wizard opens, and when the config changes underneath us.
    pub fn release_all(&mut self) -> Vec<Output> {
        let mut out = Vec::new();
        self.release_all_into(&mut out);
        self.last = None;
        out
    }

    fn release_all_into(&mut self, out: &mut Vec<Output>) {
        let mut targets = Vec::new();
        for st in &mut self.states {
            if st.pressed {
                if let Some(target) = st.target.take() {
                    targets.push(target);
                }
            }
            st.pressed = false;
            st.accum = 0.0;
            st.mx = 0.0;
            st.my = 0.0;
        }
        for target in &targets {
            self.release(target, out);
        }

        // Safety net: anything still marked down goes up. Without this a
        // config reload while a mapped key is held would leave it stuck.
        let leftovers: Vec<KeyCode> = std::mem::take(&mut self.key_order);
        for key in leftovers.into_iter().rev() {
            self.key_counts.remove(&key);
            out.push(Output::Key { key, down: false });
        }
        for (i, count) in self.mouse_counts.iter_mut().enumerate() {
            if *count > 0 {
                *count = 0;
                out.push(Output::MouseButton {
                    button: [MouseButton::Left, MouseButton::Right, MouseButton::Middle][i],
                    down: false,
                });
            }
        }
    }

    fn press(&mut self, target: &Target, out: &mut Vec<Output>) {
        match target {
            Target::Keys { keys } => {
                for &key in keys {
                    let count = self.key_counts.entry(key).or_insert(0);
                    if *count == 0 {
                        self.key_order.push(key);
                        out.push(Output::Key { key, down: true });
                    }
                    *count = count.saturating_add(1);
                }
            }
            Target::Mouse { button } => {
                let count = &mut self.mouse_counts[button.index()];
                if *count == 0 {
                    out.push(Output::MouseButton {
                        button: *button,
                        down: true,
                    });
                }
                *count = count.saturating_add(1);
            }
            _ => {}
        }
    }

    fn release(&mut self, target: &Target, out: &mut Vec<Output>) {
        match target {
            Target::Keys { keys } => {
                // Reverse press order: release the last pressed key first,
                // e.g. K comes up before Ctrl.
                for &key in keys.iter().rev() {
                    let Some(count) = self.key_counts.get_mut(&key) else {
                        continue;
                    };
                    if *count == 0 {
                        continue;
                    }
                    *count -= 1;
                    if *count == 0 {
                        if let Some(pos) = self.key_order.iter().position(|&k| k == key) {
                            self.key_order.remove(pos);
                        }
                        out.push(Output::Key { key, down: false });
                    }
                }
            }
            Target::Mouse { button } => {
                let count = &mut self.mouse_counts[button.index()];
                if *count > 0 {
                    *count -= 1;
                    if *count == 0 {
                        out.push(Output::MouseButton {
                            button: *button,
                            down: false,
                        });
                    }
                }
            }
            _ => {}
        }
    }
}

fn level(source: Source, pad: &Pad) -> f32 {
    match source {
        Source::Buttons { mask } => {
            if mask != 0 && pad.buttons & mask == mask {
                1.0
            } else {
                0.0
            }
        }
        Source::Lt => pad.lt as f32 / 255.0,
        Source::Rt => pad.rt as f32 / 255.0,
        Source::RightStick => {
            let x = pad.rx as f32 / 32767.0;
            let y = pad.ry as f32 / 32767.0;
            (x * x + y * y).sqrt().min(1.0)
        }
    }
}

fn threshold(source: Source) -> f32 {
    match source {
        Source::Lt | Source::Rt => 0.4,
        Source::RightStick => 0.5,
        Source::Buttons { .. } => 1.0,
    }
}

/// Right-stick vector -> pointer delta in pixels for this tick.
/// In `Pad`, positive stick Y points down (screen orientation), which matches
/// mouse motion. The controller thread converts hardware Y to that convention.
fn stick_delta(rx: i16, ry: i16, dt: f32) -> (f32, f32) {
    let x = rx as f32 / 32767.0;
    let y = ry as f32 / 32767.0;
    let mag = (x * x + y * y).sqrt();
    if mag <= STICK_DEADZONE {
        return (0.0, 0.0);
    }
    let norm = ((mag - STICK_DEADZONE) / (1.0 - STICK_DEADZONE)).min(1.0);
    // A mild curve keeps small corrections precise and still allows a fast
    // full-deflection sweep.
    let curved = 0.3 * norm + 0.7 * norm * norm;
    let speed = POINTER_SPEED * curved / mag;
    (x * speed * dt, y * speed * dt)
}

// ---------------------------------------------------------------- self test

fn sim_step(engine: &mut Engine, pad: Pad, config: &Config, at: &mut Instant) -> Vec<Output> {
    *at += Duration::from_millis(8);
    engine.tick(&pad, config, *at)
}

/// Human-readable form of one injected output, e.g. `down Ctrl`.
/// Shared by `--selftest` and the test page, which shows what the engine would
/// have sent without actually sending it.
pub fn output_label(output: &Output) -> String {
    match *output {
        Output::Key { key, down } => {
            format!("{} {}", if down { "down" } else { "up" }, key.label())
        }
        Output::MouseButton { button, down } => {
            format!("{} {:?} button", if down { "down" } else { "up" }, button)
        }
        Output::MouseMove { dx, dy } => format!("move {dx},{dy}"),
        Output::Wheel { delta } => format!("wheel {delta}"),
    }
}

fn describe(outputs: &[Output]) -> String {
    outputs.iter().map(output_label).collect::<Vec<_>>().join(", ")
}

/// Deterministic checks for `--selftest`; no hardware and no injection.
pub fn selftest_report() -> String {
    let mut out = String::from("\n-- mapping engine --\n");
    let mut failures = 0;
    let mut checks = 0;

    let mut config = Config::default();
    config.set_binding(
        Source::Buttons { mask: BTN_A },
        Target::Keys {
            keys: vec![KeyCode::ControlLeft, KeyCode::KeyK],
        },
    );
    config.set_binding(Source::RightStick, Target::MouseMove);
    config.set_binding(Source::Lt, Target::WheelDown);
    config.set_binding(Source::Rt, Target::WheelUp);
    config.set_toggle_combo(Some(BTN_A | BTN_B));

    checks += 1;
    let roundtrip = Config::from_json(&config.to_json());
    let roundtrip_ok = roundtrip.as_ref().is_ok_and(|roundtrip| {
        roundtrip.enabled == config.enabled
            && roundtrip.toggle_combo == config.toggle_combo
            && roundtrip.bindings == config.bindings
    });
    if roundtrip_ok {
        out.push_str("PASS  config serialization round-trip\n");
    } else {
        failures += 1;
        out.push_str(&format!(
            "FAIL  config serialization round-trip: {:?}\n  wrote:\n{}\n",
            roundtrip.err(),
            config.to_json()
        ));
    }

    let mut engine = Engine::new();
    let mut now = Instant::now();
    let mut pad = Pad {
        connected: true,
        ..Pad::default()
    };

    checks += 1;
    let idle = sim_step(&mut engine, pad, &config, &mut now);
    if idle.is_empty() {
        out.push_str("PASS  idle pad emits nothing\n");
    } else {
        failures += 1;
        out.push_str(&format!("FAIL  idle pad emitted {}\n", describe(&idle)));
    }

    checks += 1;
    pad.buttons = BTN_A;
    let down = sim_step(&mut engine, pad, &config, &mut now);
    let down_ok = down
        == vec![
            Output::Key {
                key: KeyCode::ControlLeft,
                down: true,
            },
            Output::Key {
                key: KeyCode::KeyK,
                down: true,
            },
        ];
    if down_ok {
        out.push_str("PASS  A -> Ctrl+K key down (in order)\n");
    } else {
        failures += 1;
        out.push_str(&format!("FAIL  A down: {}\n", describe(&down)));
    }

    checks += 1;
    let held = sim_step(&mut engine, pad, &config, &mut now);
    if held.is_empty() {
        out.push_str("PASS  held button does not repeat\n");
    } else {
        failures += 1;
        out.push_str(&format!(
            "FAIL  held button repeated: {}\n",
            describe(&held)
        ));
    }

    checks += 1;
    pad.buttons = 0;
    let up = sim_step(&mut engine, pad, &config, &mut now);
    let up_ok = up
        == vec![
            Output::Key {
                key: KeyCode::KeyK,
                down: false,
            },
            Output::Key {
                key: KeyCode::ControlLeft,
                down: false,
            },
        ];
    if up_ok {
        out.push_str("PASS  release -> Ctrl+K up (reverse order)\n");
    } else {
        failures += 1;
        out.push_str(&format!("FAIL  A up: {}\n", describe(&up)));
    }

    // Right stick -> pointer: hold full-right for 80 ms.
    checks += 1;
    pad.rx = 30000;
    let mut px = 0;
    let mut py = 0;
    for _ in 0..10 {
        let outs = sim_step(&mut engine, pad, &config, &mut now);
        for o in outs {
            if let Output::MouseMove { dx, dy } = o {
                px += dx;
                py += dy;
            }
        }
    }
    if px > 30 && py == 0 {
        out.push_str(&format!("PASS  right stick -> mouse move ({px}px right)\n"));
    } else {
        failures += 1;
        out.push_str(&format!(
            "FAIL  right stick -> mouse move (dx={px}, dy={py})\n"
        ));
    }

    // LT -> wheel down, RT -> wheel up.
    checks += 1;
    pad.rx = 0;
    pad.lt = 255;
    let mut wheel = 0;
    for _ in 0..16 {
        for o in sim_step(&mut engine, pad, &config, &mut now) {
            if let Output::Wheel { delta } = o {
                wheel += delta;
            }
        }
    }
    let lt_ok = wheel < 0;
    pad.lt = 0;
    pad.rt = 255;
    let mut wheel_up = 0;
    for _ in 0..16 {
        for o in sim_step(&mut engine, pad, &config, &mut now) {
            if let Output::Wheel { delta } = o {
                wheel_up += delta;
            }
        }
    }
    let rt_ok = wheel_up > 0;
    if lt_ok && rt_ok {
        out.push_str(&format!(
            "PASS  triggers -> wheel (LT {wheel}, RT +{wheel_up})\n"
        ));
    } else {
        failures += 1;
        out.push_str(&format!(
            "FAIL  triggers -> wheel (LT {wheel}, RT {wheel_up})\n"
        ));
    }

    // Disconnect while a key is held: everything must come back up.
    checks += 1;
    pad.buttons = BTN_A;
    pad.rt = 0;
    let _ = sim_step(&mut engine, pad, &config, &mut now);
    pad.connected = false;
    let disconnected = sim_step(&mut engine, pad, &config, &mut now);
    let released = disconnected.iter().any(|o| {
        matches!(
            o,
            Output::Key {
                key: KeyCode::KeyK,
                down: false
            }
        )
    });
    if released {
        out.push_str("PASS  disconnect releases held keys\n");
    } else {
        failures += 1;
        out.push_str(&format!(
            "FAIL  disconnect did not release keys: {}\n",
            describe(&disconnected)
        ));
    }

    // Disabling mapping must release the same way.
    checks += 1;
    pad.connected = true;
    pad.buttons = BTN_A;
    let _ = sim_step(&mut engine, pad, &config, &mut now);
    config.set_enabled(false);
    let disabled = sim_step(&mut engine, pad, &config, &mut now);
    let disabled_ok = disabled.iter().any(|o| {
        matches!(
            o,
            Output::Key {
                key: KeyCode::ControlLeft,
                down: false
            }
        )
    });
    if disabled_ok {
        out.push_str("PASS  disabling mapping releases held keys\n");
    } else {
        failures += 1;
        out.push_str(&format!(
            "FAIL  disabling mapping did not release keys: {}\n",
            describe(&disabled)
        ));
    }

    // Key reference counting: two bindings emitting the same key.
    checks += 1;
    let mut shared = Config::default();
    shared.set_binding(
        Source::Buttons { mask: BTN_A },
        Target::Keys {
            keys: vec![KeyCode::Space],
        },
    );
    shared.set_binding(
        Source::Buttons { mask: BTN_B },
        Target::Keys {
            keys: vec![KeyCode::Space],
        },
    );
    let mut eng = Engine::new();
    let mut t = Instant::now();
    let mut p = Pad {
        connected: true,
        buttons: BTN_A,
        ..Pad::default()
    };
    let _ = sim_step(&mut eng, p, &shared, &mut t);
    p.buttons = BTN_A | BTN_B;
    let _ = sim_step(&mut eng, p, &shared, &mut t);
    p.buttons = BTN_B;
    let after_a = sim_step(&mut eng, p, &shared, &mut t);
    let count_ok = !after_a.iter().any(|o| {
        matches!(
            o,
            Output::Key {
                key: KeyCode::Space,
                down: false
            }
        )
    });
    p.buttons = 0;
    let after_b = sim_step(&mut eng, p, &shared, &mut t);
    let count_ok = count_ok
        && after_b.iter().any(|o| {
            matches!(
                o,
                Output::Key {
                    key: KeyCode::Space,
                    down: false
                }
            )
        });
    if count_ok {
        out.push_str("PASS  shared keys are reference counted\n");
    } else {
        failures += 1;
        out.push_str("FAIL  shared key release (a binding released a shared key early)\n");
    }

    // Long-press toggle gesture: 2 s, one shot per hold, re-arm on release.
    checks += 1;
    let mut watch = ToggleWatch::new();
    let t0 = Instant::now();
    let combo = Some(BTN_A | BTN_B);
    let held_at_start = watch.feed(combo, BTN_A | BTN_B, t0);
    let released = watch.feed(combo, 0, t0 + Duration::from_millis(100));
    let pressed = watch.feed(combo, BTN_A | BTN_B, t0 + Duration::from_millis(200));
    let early = watch.feed(combo, BTN_A | BTN_B, t0 + Duration::from_millis(1900));
    if !held_at_start && !released && !pressed && !early {
        out.push_str("PASS  toggle ignores a pre-held combo and waits for 2 s\n");
    } else {
        failures += 1;
        out.push_str("FAIL  toggle fired too early or on a pre-held combo\n");
    }

    checks += 1;
    let fired = watch.feed(combo, BTN_A | BTN_B, t0 + Duration::from_millis(2200));
    let repeated = watch.feed(combo, BTN_A | BTN_B, t0 + Duration::from_millis(4000));
    if fired && !repeated {
        out.push_str("PASS  toggle fires after 2 s, once per hold\n");
    } else {
        failures += 1;
        out.push_str(&format!(
            "FAIL  toggle timing (fired={fired}, repeated={repeated})\n"
        ));
    }

    checks += 1;
    let released_again = watch.feed(combo, 0, t0 + Duration::from_millis(4100));
    let pressed_again = watch.feed(combo, BTN_A | BTN_B, t0 + Duration::from_millis(4200));
    let refired = watch.feed(combo, BTN_A | BTN_B, t0 + Duration::from_millis(6300));
    if !released_again && !pressed_again && refired {
        out.push_str("PASS  toggle re-arms after release\n");
    } else {
        failures += 1;
        out.push_str(&format!(
            "FAIL  toggle re-arm (released={released_again}, pressed={pressed_again}, refired={refired})\n"
        ));
    }

    out.push_str(&format!("{checks} mapping checks, {failures} failure(s)\n"));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_presses_and_releases_in_order() {
        let mut config = Config::default();
        config.set_binding(
            Source::Buttons { mask: BTN_A },
            Target::Keys {
                keys: vec![KeyCode::ControlLeft, KeyCode::KeyK],
            },
        );
        let mut engine = Engine::new();
        let mut now = Instant::now();
        let mut pad = Pad {
            connected: true,
            buttons: BTN_A,
            ..Pad::default()
        };
        let down = engine.tick(&pad, &config, now);
        assert_eq!(
            down,
            vec![
                Output::Key {
                    key: KeyCode::ControlLeft,
                    down: true
                },
                Output::Key {
                    key: KeyCode::KeyK,
                    down: true
                }
            ]
        );
        now += Duration::from_millis(8);
        pad.buttons = 0;
        let up = engine.tick(&pad, &config, now);
        assert_eq!(
            up,
            vec![
                Output::Key {
                    key: KeyCode::KeyK,
                    down: false
                },
                Output::Key {
                    key: KeyCode::ControlLeft,
                    down: false
                }
            ]
        );
    }

    #[test]
    fn json_uses_canonical_key_names() {
        let mut config = Config::default();
        config.set_binding(
            Source::Buttons { mask: BTN_A },
            Target::Keys {
                keys: vec![KeyCode::Space],
            },
        );
        let json = config.to_json();
        assert!(json.contains("\"Space\""));
        let parsed = Config::from_json(&json).unwrap();
        assert_eq!(parsed.bindings, config.bindings);
    }

    #[test]
    fn an_unfinished_profile_config_collapses_to_its_first_profile() {
        let json = r#"{
            "version": 3,
            "enabled": false,
            "toggle_combo": 48,
            "profiles": [
                {
                    "id": 1,
                    "name": "默认方案",
                    "bindings": [
                        { "source": { "type": "lt" }, "target": { "type": "wheel_down" } }
                    ]
                },
                { "id": 2, "name": "方案 1", "bindings": [] }
            ],
            "active_profile": 2
        }"#;
        let config = Config::from_json(json).unwrap();
        assert!(!config.enabled);
        assert_eq!(config.toggle_combo, Some(48));
        assert_eq!(config.bindings.len(), 1);
        assert_eq!(config.bindings[0].source, Source::Lt);
        assert!(config.bindings[0].target == Target::WheelDown);

        let saved = config.to_json();
        assert!(saved.contains("\"version\": 2"));
        assert!(!saved.contains("profiles"));
        assert_eq!(Config::from_json(&saved).unwrap().bindings, config.bindings);
    }

    #[test]
    fn targets_are_normalized_to_unique_keys() {
        let mut config = Config::default();
        config.set_binding(
            Source::Buttons { mask: BTN_A },
            Target::Keys {
                keys: vec![KeyCode::KeyA, KeyCode::KeyA, KeyCode::KeyB],
            },
        );
        assert_eq!(
            config.bindings[0].target,
            Target::Keys {
                keys: vec![KeyCode::KeyA, KeyCode::KeyB]
            }
        );
    }
}
