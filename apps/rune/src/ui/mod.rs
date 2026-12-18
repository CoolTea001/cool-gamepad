//! The Rune view layer: app shell, pages, overlays, and the glue back to the
//! shared mapping state.

pub mod controller;
pub mod labels;
pub mod theme;
pub mod widgets;

use std::sync::Arc;
use std::time::{Duration, Instant};

use cool_gamepad_core::input::BTN_A;
use cool_gamepad_core::keys::KeyCode;
use cool_gamepad_core::mapping::{Source, Target};
use cool_gamepad_core::sim::{SimStick, SimTrigger};
use rune::{
    col, el, icon, row, text, AppHandle, Color, Cx, El, Icon, Image, ImageCache, ScrollSpec,
    SurfaceFit, TextStyle, Tx, Waker,
};

use crate::icons;
use crate::state::{CaptureKind, Shared, Snapshot};
use labels::{buttons_text, platform_name, source_text, target_text};
use theme::*;
use widgets::{badge, button, dot, icon_button, kicker, nav_item, switch, ButtonKind};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Input,
    Mappings,
    Test,
    Settings,
}

impl Page {
    pub fn full_bleed(self) -> bool {
        matches!(self, Page::Input)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Error,
    Info,
}

struct Toast {
    id: u64,
    kind: ToastKind,
    title: String,
    description: Option<String>,
    expires: Instant,
}

impl Clone for Toast {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            kind: self.kind,
            title: self.title.clone(),
            description: self.description.clone(),
            expires: self.expires,
        }
    }
}

/// The capture wizard's local navigation state. The actual capture runs in
/// `AppState`; this only remembers which step is on screen.
#[derive(Clone)]
pub struct Wizard {
    pub open: bool,
    pub kind: CaptureKind,
    pub step: WizardStep,
    pub source: Option<Source>,
    pub source_label: String,
    pub keys: Vec<String>,
    pub held: Vec<String>,
    pub finishing: bool,
    pub manual_open: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WizardStep {
    Source,
    Target,
}

impl Default for Wizard {
    fn default() -> Self {
        Self {
            open: false,
            kind: CaptureKind::Binding,
            step: WizardStep::Source,
            source: None,
            source_label: String::new(),
            keys: Vec::new(),
            held: Vec::new(),
            finishing: false,
            manual_open: false,
        }
    }
}

impl Wizard {
    pub fn reset(&mut self, kind: CaptureKind) {
        *self = Wizard {
            open: true,
            kind,
            ..Wizard::default()
        };
    }
}

pub struct Cool {
    pub shared: Shared,
    pub page: Page,
    pub wizard: Wizard,
    toasts: Vec<Toast>,
    next_toast: u64,
    pub clear_armed_at: Option<Instant>,
    pub autostart_busy: bool,
    pub seen_revision: u64,
    waker: Option<Waker>,
    image_cache: Option<ImageCache>,
    brand: Option<Image>,
    controller_svg: Option<Image>,
    pub sim_held: std::collections::HashSet<String>,
    pub app_handle: Option<AppHandle<Cool>>,
    /// Which page-scoped fast refresh is active. The old React app polled at
    /// 55 ms on the input/test pages and 120 ms elsewhere; here the controller
    /// wakes the UI on changes and this only affects any timer-driven work.
    pub last_snapshot_poll: f64,
}

impl Cool {
    pub fn new(shared: Shared) -> Self {
        let seen_revision = shared.revision();
        Self {
            shared,
            page: Page::Mappings,
            wizard: Wizard::default(),
            toasts: Vec::new(),
            next_toast: 0,
            clear_armed_at: None,
            autostart_busy: false,
            seen_revision,
            waker: None,
            image_cache: None,
            brand: None,
            controller_svg: None,
            sim_held: Default::default(),
            app_handle: None,
            last_snapshot_poll: 0.0,
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        self.shared.snapshot(Instant::now())
    }

    pub fn install_waker(&mut self, waker: Waker) {
        self.shared.install_waker(waker.clone());
        self.waker = Some(waker.clone());
        let cache = ImageCache::new(waker);
        let bytes: Arc<[u8]> = include_bytes!("../../assets/cool-gamepad.webp")
            .to_vec()
            .into();
        self.brand = Some(cache.load(bytes));
        let svg: Arc<[u8]> = include_bytes!("../../assets/controller.svg")
            .to_vec()
            .into();
        self.controller_svg = Some(cache.load(svg));
        self.image_cache = Some(cache);
    }

    pub fn add_toast(
        &mut self,
        kind: ToastKind,
        title: impl Into<String>,
        description: Option<String>,
    ) {
        self.next_toast = self.next_toast.wrapping_add(1);
        let toast = Toast {
            id: self.next_toast,
            kind,
            title: title.into(),
            description,
            expires: Instant::now() + Duration::from_millis(3200),
        };
        self.toasts.push(toast);
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
        if let Some(waker) = self.waker.clone() {
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(3200));
                waker();
            });
        }
    }

    pub fn toast_err(&mut self, title: impl Into<String>) {
        self.add_toast(ToastKind::Error, title, None);
    }

    pub fn toast_ok(&mut self, title: impl Into<String>) {
        self.add_toast(ToastKind::Success, title, None);
    }

    fn wake_later(&self, delay: Duration) {
        if let Some(waker) = self.waker.clone() {
            std::thread::spawn(move || {
                std::thread::sleep(delay);
                waker();
            });
        }
    }

    // ------------------------------------------------------------- actions

    pub fn set_page(&mut self, page: Page) {
        self.page = page;
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.shared.with(|state, _| state.set_enabled(enabled));
    }

    pub fn remove_binding(&mut self, source: Source) {
        self.shared.with(|state, _| state.remove_binding(source));
    }

    pub fn clear_bindings(&mut self) {
        self.shared.with(|state, _| state.clear_bindings());
        self.clear_armed_at = None;
        self.toast_ok("已清空全部映射");
    }

    /// Clicking a preset toggles the exact same source→target pair.
    pub fn toggle_preset(&mut self, source: Source, target: Target) {
        let snap = self.snapshot();
        let existing = snap
            .bindings
            .iter()
            .find(|binding| binding.source == source)
            .map(|binding| &binding.target);
        match existing {
            Some(found) if *found == target => {
                self.remove_binding(source);
            }
            Some(_) => {
                self.shared.with(|state, _| {
                    let _ = state.set_binding(source, target);
                });
            }
            None => {
                self.shared.with(|state, _| {
                    let _ = state.set_binding(source, target);
                });
            }
        }
    }

    pub fn start_wizard(&mut self, kind: CaptureKind) {
        match self
            .shared
            .with(|state, injector| state.start_capture(kind, injector))
        {
            Ok(()) => {
                self.wizard.reset(kind);
            }
            Err(error) => self.toast_err(error),
        }
    }

    pub fn cancel_wizard(&mut self) {
        if !self.wizard.open || self.wizard.finishing {
            return;
        }
        self.shared.with(|state, _| state.cancel_capture());
        self.wizard = Wizard::default();
    }

    pub fn choose_analog(&mut self, source: Source) {
        if !self.wizard.open
            || self.wizard.kind != CaptureKind::Binding
            || self.wizard.step != WizardStep::Source
        {
            return;
        }
        self.wizard.source = Some(source);
        self.wizard.source_label = match source {
            Source::RightStick => "右摇杆".into(),
            Source::Lt => "LT".into(),
            Source::Rt => "RT".into(),
            Source::Buttons { .. } => {
                source_text(&cool_gamepad_core::mapping::source_label(source))
            }
        };
        self.wizard.step = WizardStep::Target;
        self.wizard.held.clear();
        self.wizard.keys.clear();
    }

    pub fn finish_binding(&mut self, target: Target) {
        if !self.wizard.open || self.wizard.kind != CaptureKind::Binding || self.wizard.finishing {
            return;
        }
        let Some(source) = self.wizard.source else {
            return;
        };
        if matches!(&target, Target::Keys { keys } if keys.is_empty()) {
            self.toast_err("请至少选择一个按键。");
            return;
        }
        self.wizard.finishing = true;
        match self
            .shared
            .with(|state, _| state.finish_binding(source, target))
        {
            Ok(()) => {
                self.wizard = Wizard::default();
                self.toast_ok("映射已保存");
            }
            Err(error) => {
                self.wizard.finishing = false;
                self.toast_err(error);
            }
        }
    }

    pub fn finish_toggle(&mut self, combo: u16) {
        if !self.wizard.open || self.wizard.kind != CaptureKind::Toggle || self.wizard.finishing {
            return;
        }
        if combo == 0 {
            return;
        }
        self.wizard.finishing = true;
        match self.shared.with(|state, _| state.finish_toggle(combo)) {
            Ok(()) => {
                self.wizard = Wizard::default();
                self.toast_ok("切换手势已保存");
            }
            Err(error) => {
                self.wizard.finishing = false;
                self.toast_err(error);
            }
        }
    }

    pub fn set_autostart(&mut self, enabled: bool) {
        if self.autostart_busy {
            return;
        }
        self.autostart_busy = true;
        let result = self
            .shared
            .with(|state, _| state.set_autostart_enabled(enabled));
        self.autostart_busy = false;
        match result {
            Ok(()) => self.toast_ok(if enabled {
                "已设为登录时自动启动"
            } else {
                "已取消登录时自动启动"
            }),
            Err(error) => self.toast_err(error),
        }
    }

    pub fn set_toggle_combo(&mut self, combo: Option<u16>) {
        self.shared.with(|state, _| state.set_toggle_combo(combo));
    }

    pub fn sim_button(&mut self, bit: u16, down: bool) {
        let _ = self
            .shared
            .with(|state, _| state.sim_button(bit, down, Instant::now()));
    }

    pub fn sim_trigger(&mut self, trigger: SimTrigger, value: u8) {
        let _ = self
            .shared
            .with(|state, _| state.sim_trigger(trigger, value, Instant::now()));
    }

    pub fn sim_stick(&mut self, stick: SimStick, x: i16, y: i16) {
        let _ = self
            .shared
            .with(|state, _| state.sim_stick(stick, x, y, Instant::now()));
    }

    pub fn pulse_wake(&self) {
        if let Some(waker) = &self.waker {
            waker();
        }
    }

    pub fn sim_connect_toggle(&mut self) {
        let snap = self.snapshot();
        if snap.sim.active {
            self.shared.with(|state, _| state.sim_disconnect());
        } else {
            match self.shared.with(|state, _| state.sim_connect()) {
                Ok(()) => self.add_toast(
                    ToastKind::Success,
                    "模拟手柄已连接",
                    Some("现在点击手柄上的按键，Cool Gamepad 会像收到真实输入一样响应。".into()),
                ),
                Err(error) => self.toast_err(error),
            }
        }
    }

    pub fn quit(&mut self, tx: &mut Tx) {
        tx.quit();
    }

    pub fn toggle_clear_armed(&mut self) {
        let armed = self
            .clear_armed_at
            .is_some_and(|at| at.elapsed() < Duration::from_millis(3200));
        if armed {
            self.clear_bindings();
        } else {
            self.clear_armed_at = Some(Instant::now());
            self.wake_later(Duration::from_millis(3200));
        }
    }
}

// ------------------------------------------------------------------ events

pub fn setup(state: &mut Cool, waker: Waker) {
    state.install_waker(waker);
    state.shared.set_ui_visible(true);
    if !rune::is_headless() {
        if let Some(handle) = state.app_handle.clone() {
            // A tray app has no Dock tile in the app switcher. Tray creation is
            // here rather than in `on_ready` so a windowless `--hidden` launch
            // installs its only UI surface too.
            handle.set_dock_icon(false);
            crate::shell::install_tray(handle, state.shared.clone());
        }
    }
}

pub fn poll(state: &mut Cool, now: f64, _tx: &mut Tx) -> bool {
    state.shared.set_ui_visible(true);
    state.last_snapshot_poll = now;
    let mut changed = false;

    let revision = state.shared.revision();
    if revision != state.seen_revision {
        state.seen_revision = revision;
        changed = true;
    }

    // Expire the two-step "clear all" arm and transient toasts.
    if state
        .clear_armed_at
        .is_some_and(|at| at.elapsed() >= Duration::from_millis(3200))
    {
        state.clear_armed_at = None;
        changed = true;
    }
    if !state.toasts.is_empty() {
        let before = state.toasts.len();
        let now = Instant::now();
        state.toasts.retain(|toast| toast.expires > now);
        if state.toasts.len() != before {
            changed = true;
        }
    }

    // Feed the wizard from the real capture state when the controller thread
    // has advanced it. This is the same watch-on-snapshot logic the Vue store had.
    if state.wizard.open && !state.wizard.finishing {
        let snap = state.snapshot();
        if snap.capture.active {
            if let Some(mask) = snap.capture.captured_buttons {
                match (state.wizard.kind, state.wizard.step) {
                    (CaptureKind::Binding, WizardStep::Source) => {
                        state.wizard.source = Some(Source::Buttons { mask });
                        state.wizard.source_label = buttons_text(mask);
                        state.wizard.step = WizardStep::Target;
                        state.wizard.held.clear();
                        state.wizard.keys.clear();
                        changed = true;
                    }
                    (CaptureKind::Toggle, _) => {
                        state.finish_toggle(mask);
                        changed = true;
                    }
                    _ => {}
                }
            }
        }
    }
    changed
}

pub fn on_close(state: &mut Cool, _tx: &mut Tx) {
    state.shared.set_ui_visible(false);
    state.shared.with(|state, _| {
        state.cancel_capture();
        state.sim_disconnect();
    });
    state.wizard = Wizard::default();
    state.toasts.clear();
}

pub fn on_quit(state: &mut Cool, _tx: &mut Tx) {
    state.shared.set_ui_visible(false);
    state
        .shared
        .with(|state, injector| state.shutdown(injector));
}

// ------------------------------------------------------------------- view

pub fn view(state: &Cool, _cx: &mut Cx<Cool>) -> El {
    state.shared.set_ui_visible(true);
    let p = theme::palette();
    let snap = state.snapshot();

    let mut content = row()
        .w_full()
        .h_full()
        .fill(p.bg)
        .child(sidebar(state, &snap, &p));

    if snap.error.is_some() && state.page != Page::Input {
        // keep the error visible in the page via banners
    }

    content = content.child(main_area(state, &snap, &p));

    let mut root = el().w_full().h_full().child(content);
    if !state.toasts.is_empty() {
        root = root.child(toast_layer(state, &p));
    }
    if state.wizard.open {
        root = root.child(wizard_layer(state, &snap, &p));
    }
    root
}

fn brand_image(state: &Cool, size: f32, radius: f32) -> El {
    let mut el = el().size(size, size).radius(radius).clip_rounded(radius);
    if let Some(image) = &state.brand {
        el = el.pixels_fit(image.pixels(), SurfaceFit::Fill);
    } else {
        el = el
            .fill(theme::palette().accent)
            .center()
            .child(icon(&icons::GAMEPAD_2, size * 0.6).color(Color::WHITE));
    }
    el.role("img").label("Cool Gamepad")
}

fn sidebar(state: &Cool, snap: &Snapshot, p: &Palette) -> El {
    let mut nav = col().key("nav").gap(4.0).w_full();
    for (page, label, glyph) in [
        (Page::Input, "输入检测", &icons::ACTIVITY),
        (Page::Mappings, "输入映射", &icons::ARROW_LEFT_RIGHT),
        (Page::Test, "模拟手柄", &icons::FLASK_CONICAL),
    ] {
        nav = nav.child(
            nav_item(label, glyph, state.page == page)
                .key(format!("nav-{label}"))
                .on_press(move |s: &mut Cool, tx: &mut Tx| {
                    s.set_page(page);
                    tx.instant();
                }),
        );
    }

    let settings_active = state.page == Page::Settings;
    let settings = {
        let mut b = el()
            .role("button")
            .label("设置")
            .focusable(true)
            .size(36.0, 36.0)
            .center()
            .radius(18.0)
            .fill(if settings_active {
                p.accent.alpha(0.1)
            } else {
                Color::TRANSPARENT
            })
            .hover(p.hover)
            .press(p.press)
            .on_press(|s: &mut Cool, tx: &mut Tx| {
                s.set_page(Page::Settings);
                tx.instant();
            });
        b = b.child(icon(&icons::SETTINGS, 16.0).color(if settings_active {
            p.accent
        } else {
            p.text_muted
        }));
        b.key("nav-settings")
    };

    let enabled = snap.enabled;
    let master =
        switch(enabled, true)
            .key("master-switch")
            .on_press(move |s: &mut Cool, tx: &mut Tx| {
                s.set_enabled(!enabled);
                tx.instant();
            });

    col()
        .key("sidebar")
        .w(232.0)
        .h_full()
        .fill(p.sidebar)
        .border_sides([0.0, 0.0, 0.0, 1.0], p.border)
        .px(12.0)
        .py(16.0)
        .gap(20.0)
        .child(
            row()
                .key("brand")
                .h(36.0)
                .px(8.0)
                .center_y()
                .gap(10.0)
                .child(brand_image(state, 36.0, 10.0))
                .child(
                    text("Cool Gamepad")
                        .font(TextStyle::new(15.0, 600.0).lh(20.0).tracking(-0.1))
                        .color(p.text),
                ),
        )
        .child(nav)
        .child(el().grow(1.0))
        .child(
            row()
                .w_full()
                .center_y()
                .gap(8.0)
                .child(settings)
                .child(el().grow(1.0))
                .child(
                    text(if enabled {
                        "映射已开启"
                    } else {
                        "映射已暂停"
                    })
                    .font(theme::SMALL)
                    .color(p.text_muted),
                )
                .child(master),
        )
}

fn main_area(state: &Cool, snap: &Snapshot, p: &Palette) -> El {
    match state.page {
        Page::Input => col()
            .key("main")
            .grow(1.0)
            .min_w(0.0)
            .h_full()
            .child(input_page(state, snap, p)),
        Page::Mappings => standard_page(state, snap, p, mappings_page(state, snap, p)),
        Page::Test => standard_page(state, snap, p, test_page(state, snap, p)),
        Page::Settings => standard_page(state, snap, p, settings_page(state, snap, p)),
    }
}

fn standard_page(state: &Cool, snap: &Snapshot, p: &Palette, content: El) -> El {
    col()
        .key("main")
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .child(
            col()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(
                    col()
                        .w_full()
                        .max_w(1320.0)
                        .self_center()
                        .px(24.0)
                        .pt(20.0)
                        .pb(36.0)
                        .gap(16.0)
                        .child(banners(state, snap, p))
                        .child(content),
                ),
        )
        .child(footer(snap, p))
}

fn footer(snap: &Snapshot, p: &Palette) -> El {
    let mapping = if snap.enabled {
        "映射已开启"
    } else {
        "映射已暂停"
    };
    row()
        .w_full()
        .h(34.0)
        .px(24.0)
        .center_y()
        .justify_between()
        .border_sides([1.0, 0.0, 0.0, 0.0], p.border)
        .child(
            text(format!("Cool Gamepad v{}", snap.version))
                .font(theme::MONO_SMALL)
                .color(p.text_dim),
        )
        .child(
            text(format!(
                "后台运行中 · {mapping} · {} 条映射",
                snap.bindings.len()
            ))
            .font(theme::MONO_SMALL)
            .color(p.text_dim),
        )
}

fn banners(_state: &Cool, snap: &Snapshot, p: &Palette) -> El {
    let mut list = col().key("banners").w_full().gap(8.0);
    if !snap.inject_available {
        list = list.child(banner(
            p,
            &icons::SHIELD_ALERT,
            p.danger,
            "还没有输入控制权限",
            "Cool Gamepad 需要系统授权才能模拟键鼠输入。macOS 请在“系统设置 → 隐私与安全性 → 辅助功能”中允许本应用，然后重新打开窗口。",
        ));
    } else if snap.inject_blocked {
        let description = match &snap.inject_error {
            Some(error) => format!(
                "系统拒绝了模拟输入：{error}。如果目标程序以管理员身份运行，请用相同权限启动本应用。"
            ),
            None => "系统拒绝了模拟输入。如果目标程序以管理员身份运行，请用相同权限启动本应用。".to_string(),
        };
        list = list.child(banner(
            p,
            &icons::TRIANGLE_ALERT,
            p.warning,
            "输入注入被拦截",
            &description,
        ));
    }
    if let Some(error) = &snap.error {
        list = list.child(banner(p, &icons::CIRCLE_ALERT, p.danger, "运行提示", error));
    }
    if snap.save_failed {
        list = list.child(banner(
            p,
            &icons::TRIANGLE_ALERT,
            p.warning,
            "映射未保存",
            "配置目录不可写。更改只在本次运行中生效。",
        ));
    }
    list
}

fn banner(p: &Palette, glyph: &'static Icon, color: Color, title: &str, detail: &str) -> El {
    col()
        .w_full()
        .gap(2.0)
        .px(12.0)
        .py(10.0)
        .radius(6.0)
        .fill(color.alpha(0.08))
        .border(1.0, color.alpha(0.32))
        .child(
            row()
                .center_y()
                .gap(8.0)
                .child(icon(glyph, 15.0).color(color))
                .child(text(title.to_string()).font(theme::H3).color(color)),
        )
        .child(
            text(detail.to_string())
                .font(theme::SMALL)
                .color(p.text_muted)
                .wrap(),
        )
}

fn page_header(p: &Palette, kicker_text: &str, title: &str, lede: &str, actions: Vec<El>) -> El {
    let mut action_row = row().center_y().gap(8.0);
    for action in actions {
        action_row = action_row.child(action);
    }
    row()
        .w_full()
        .items_end()
        .justify_between()
        .gap(16.0)
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(4.0)
                .child(kicker(kicker_text, p.accent))
                .child(text(title.to_string()).font(theme::TITLE).color(p.text))
                .child(
                    text(lede.to_string())
                        .font(theme::LEDE)
                        .color(p.text_muted)
                        .wrap()
                        .max_w(620.0)
                        .mt(2.0),
                ),
        )
        .child(action_row)
}

// ----------------------------------------------------------------- mappings

fn mappings_page(state: &Cool, snap: &Snapshot, p: &Palette) -> El {
    let bindings = &snap.bindings;
    let armed = state
        .clear_armed_at
        .is_some_and(|at| at.elapsed() < Duration::from_millis(3200));
    let mut actions = Vec::new();
    actions.push(
        button(
            if armed {
                "再点一次以清空"
            } else {
                "清空全部"
            },
            None,
            ButtonKind::Outline,
            false,
            !bindings.is_empty(),
        )
        .key("clear-all")
        .on_press(|s: &mut Cool, tx: &mut Tx| {
            s.toggle_clear_armed();
            tx.instant();
        }),
    );
    actions.push(
        button(
            "添加映射",
            Some(&icons::PLUS),
            ButtonKind::Primary,
            false,
            true,
        )
        .key("add-binding")
        .on_press(|s: &mut Cool, tx: &mut Tx| {
            s.start_wizard(CaptureKind::Binding);
            tx.instant();
        }),
    );

    let header = page_header(
        p,
        "MAPPINGS",
        "输入映射",
        "把手柄按键、摇杆和扳机映射到键盘按键与鼠标操作。关闭窗口后，映射会继续在托盘中运行。",
        actions,
    );

    let connected = snap.pad.connected;
    let device_name = if connected {
        snap.device.clone().unwrap_or_else(|| "手柄".into())
    } else {
        "未连接手柄".into()
    };
    let device_sub = if !connected {
        "连接手柄后即可开始映射".to_string()
    } else {
        format!("{} Hz · Xbox 手柄", snap.poll_hz)
    };
    let binding_sub = if !snap.enabled {
        "映射已暂停".to_string()
    } else if bindings.is_empty() {
        "添加第一条映射".to_string()
    } else {
        format!("{} 条映射在后台生效", bindings.len())
    };
    let app_sub = format!(
        "{} · {}",
        platform_name(&snap.platform),
        if snap.autostart {
            "登录时自启"
        } else {
            "手动启动"
        }
    );

    let stats = row()
        .w_full()
        .radius(6.0)
        .border(1.0, p.border)
        .fill(p.card)
        .child(status_cell(
            p,
            "CONTROLLER",
            &device_name,
            &device_sub,
            if connected { p.accent } else { p.border_strong },
            false,
        ))
        .child(status_cell(
            p,
            "APP",
            &format!("v{}", snap.version),
            &app_sub,
            p.accent,
            true,
        ))
        .child(status_cell(
            p,
            "BINDINGS",
            &bindings.len().to_string(),
            &binding_sub,
            p.border_strong,
            true,
        ));

    let list = binding_list(state, snap, p);
    let presets = presets_section(state, snap, p);

    col()
        .w_full()
        .gap(16.0)
        .child(header)
        .child(stats)
        .child(list)
        .child(presets)
}

fn status_cell(
    p: &Palette,
    label: &str,
    value: &str,
    sub: &str,
    dot_color: Color,
    left_border: bool,
) -> El {
    let mut cell = col()
        .grow(1.0)
        .min_w(0.0)
        .px(16.0)
        .py(14.0)
        .gap(4.0)
        .child(kicker(label, p.text_dim))
        .child(
            row()
                .center_y()
                .gap(7.0)
                .w_full()
                .child(dot(dot_color, 5.0))
                .child(
                    text(value.to_string())
                        .font(theme::VALUE)
                        .color(p.text)
                        .truncate()
                        .min_w(0.0),
                ),
        )
        .child(
            text(sub.to_string())
                .font(theme::SMALL)
                .color(p.text_muted)
                .truncate()
                .min_w(0.0),
        );
    if left_border {
        cell = cell.border_sides([0.0, 0.0, 0.0, 1.0], p.border);
    }
    cell
}

fn binding_list(_state: &Cool, snap: &Snapshot, p: &Palette) -> El {
    let mut list_col = col().gap(6.0).w_full();
    if snap.bindings.is_empty() {
        list_col = list_col.child(
            col()
                .w_full()
                .min_h(220.0)
                .center()
                .gap(6.0)
                .radius(6.0)
                .border(1.0, p.border)
                .fill(p.bg.alpha(0.35))
                .child(
                    el()
                        .size(48.0, 48.0)
                        .center()
                        .radius(8.0)
                        .fill(p.accent.alpha(0.10))
                        .border(1.0, p.accent.alpha(0.20))
                        .child(icon(&icons::GAMEPAD_2, 24.0).color(p.accent)),
                )
                .child(text("还没有映射").font(theme::H3).color(p.text))
                .child(
                    text("按下一个手柄按键或组合，再选择要发送的键盘或鼠标操作，就能建立第一条映射。")
                        .font(theme::SMALL)
                        .color(p.text_muted)
                        .wrap()
                        .max_w(350.0),
                )
                .child(
                    button("添加第一条映射", Some(&icons::PLUS), ButtonKind::Primary, false, true)
                        .on_press(|s: &mut Cool, tx: &mut Tx| {
                            s.start_wizard(CaptureKind::Binding);
                            tx.instant();
                        }),
                )
                .pt(0.0),
        );
    } else {
        for binding in &snap.bindings {
            let source = binding.source;
            let active = binding.active;
            let row_fill = if active {
                p.accent.alpha(0.05)
            } else {
                Color::TRANSPARENT
            };
            let row_border = if active {
                p.accent.alpha(0.35)
            } else {
                p.border
            };
            let item = row()
                .w_full()
                .min_h(42.0)
                .px(10.0)
                .py(6.0)
                .center_y()
                .gap(8.0)
                .radius(6.0)
                .fill(row_fill)
                .border(1.0, row_border)
                .child(dot(if active { p.accent } else { p.border_strong }, 5.0))
                .child(
                    text(source_text(&binding.source_label))
                        .font(theme::SMALL_MED)
                        .color(p.text)
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate(),
                )
                .child(
                    text("→")
                        .font(theme::MONO_SMALL)
                        .color(p.text_dim)
                        .w(18.0)
                        .center(),
                )
                .child(
                    text(target_text(&binding.target_label))
                        .font(theme::SMALL)
                        .color(p.text)
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate(),
                )
                .child(
                    text("触发")
                        .font(theme::MONO_LABEL)
                        .color(if active { p.accent } else { Color::TRANSPARENT })
                        .w(30.0)
                        .a11y_hidden(),
                )
                .child(
                    icon_button(&icons::X, "删除映射", 26.0)
                        .key(format!("remove-{}", binding.index))
                        .on_press(move |s: &mut Cool, tx: &mut Tx| {
                            s.remove_binding(source);
                            tx.instant();
                        }),
                );
            list_col = list_col.child(item);
        }
    }
    col()
        .key("bindings-card")
        .w_full()
        .fill(p.card)
        .radius(6.0)
        .border(1.0, p.border)
        .child(
            row()
                .w_full()
                .px(16.0)
                .pt(16.0)
                .pb(12.0)
                .items_start()
                .justify_between()
                .gap(8.0)
                .child(
                    col()
                        .gap(2.0)
                        .child(text("映射列表").font(theme::H2).color(p.text))
                        .child(
                            text("手柄输入 → 键鼠输出")
                                .font(theme::SMALL)
                                .color(p.text_dim),
                        ),
                )
                .child(badge(snap.bindings.len().to_string(), p)),
        )
        .child(col().w_full().px(16.0).pb(16.0).child(list_col))
}

fn presets_section(_state: &Cool, snap: &Snapshot, p: &Palette) -> El {
    let mut cards = row().w_full().gap(8.0).items_stretch();
    for (id, title, subtitle, source, target) in labels::PRESETS {
        let active = snap
            .bindings
            .iter()
            .any(|binding| binding.source == source && binding.target == target);
        let tint = if active { p.accent } else { p.text_muted };
        let glyph = labels::preset_icon(id);
        let target2 = target.clone();
        let card = col()
            .key(format!("preset-{id}"))
            .grow(1.0)
            .min_w(0.0)
            .padding(12.0)
            .gap(2.0)
            .radius(6.0)
            .fill(if active {
                p.accent.alpha(0.05)
            } else {
                Color::TRANSPARENT
            })
            .border(
                1.0,
                if active {
                    p.accent.alpha(0.45)
                } else {
                    p.border
                },
            )
            .hover(p.hover)
            .press(p.press)
            .focusable(true)
            .role("button")
            .label(title)
            .on_press(move |s: &mut Cool, tx: &mut Tx| {
                s.toggle_preset(source, target2.clone());
                tx.instant();
            })
            .child(
                row()
                    .w_full()
                    .gap(10.0)
                    .items_start()
                    .child(
                        el().size(32.0, 32.0)
                            .center()
                            .radius(6.0)
                            .fill(p.card_soft)
                            .child(icon(glyph, 16.0).color(tint)),
                    )
                    .child(
                        col()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(2.0)
                            .child(
                                text(title.to_string())
                                    .font(theme::SMALL_MED)
                                    .color(p.text)
                                    .a11y_hidden(),
                            )
                            .child(
                                text(subtitle.to_string())
                                    .font(theme::SMALL)
                                    .color(p.text_muted)
                                    .wrap()
                                    .a11y_hidden(),
                            ),
                    )
                    .child(
                        icon(if active { &icons::CHECK } else { &icons::PLUS }, 14.0)
                            .color(if active { p.accent } else { p.text_dim }),
                    ),
            );
        cards = cards.child(card);
    }
    col()
        .key("presets-card")
        .w_full()
        .padding(16.0)
        .radius(6.0)
        .border(1.0, p.border)
        .fill(p.card)
        .gap(12.0)
        .child(
            col()
                .gap(2.0)
                .child(text("快捷预设").font(theme::H2).color(p.text))
                .child(
                    text("点一下即可添加常用映射")
                        .font(theme::SMALL)
                        .color(p.text_dim),
                ),
        )
        .child(cards)
}

// ------------------------------------------------------------ input page

fn controller_status(snap: &Snapshot, p: &Palette) -> El {
    let connected = snap.pad.connected;
    let ink = if connected { p.success } else { p.warning };
    let label = if connected {
        snap.device.clone().unwrap_or_else(|| "手柄".into())
    } else {
        "未连接手柄".into()
    };
    row().center_y().gap(6.0).child(dot(ink, 5.0)).child(
        text(label)
            .font(TextStyle::new(12.0, 500.0).lh(16.0))
            .color(ink),
    )
}

fn input_page(state: &Cool, snap: &Snapshot, p: &Palette) -> El {
    col()
        .key("input-page")
        .w_full()
        .h_full()
        .center()
        .gap(10.0)
        .child(controller::diagram(state, snap, p, false, 640.0))
        .child(controller_status(snap, p))
}

// ------------------------------------------------------------- test page

fn test_page(state: &Cool, snap: &Snapshot, p: &Palette) -> El {
    let sim = &snap.sim;
    let connected = sim.active;
    let mut actions = Vec::new();
    if connected {
        actions.push(
            button(
                "断开",
                Some(&icons::UNPLUG),
                ButtonKind::Outline,
                false,
                true,
            )
            .key("sim-disconnect")
            .on_press(|s: &mut Cool, tx: &mut Tx| {
                s.sim_connect_toggle();
                tx.instant();
            }),
        );
    } else {
        actions.push(
            button(
                "连接模拟手柄",
                Some(&icons::PLUG),
                ButtonKind::Primary,
                false,
                true,
            )
            .key("sim-connect")
            .on_press(|s: &mut Cool, tx: &mut Tx| {
                s.sim_connect_toggle();
                tx.instant();
            }),
        );
    }
    let header = page_header(
        p,
        "TEST BENCH",
        "模拟手柄",
        "用鼠标或键盘按下一只虚拟手柄，Cool Gamepad 会像收到真实手柄输入一样响应：映射会触发，捕获向导能录到组合键，事件日志也会出现按键。输出只记录、不注入系统。",
        actions,
    );

    let mut left = col()
        .key("sim-card")
        .grow(1.0)
        .min_w(0.0)
        .fill(p.card)
        .radius(6.0)
        .border(1.0, p.border);
    left = left.child(
        row()
            .w_full()
            .px(16.0)
            .py(12.0)
            .center_y()
            .gap(8.0)
            .border_sides([0.0, 0.0, 1.0, 0.0], p.border)
            .child(dot(if connected { p.accent } else { p.border_strong }, 5.0))
            .child(
                text(if connected {
                    "Xbox 模拟手柄"
                } else {
                    "未连接模拟手柄"
                })
                .font(theme::SMALL_MED)
                .color(p.text),
            ),
    );

    if connected {
        let diagram = controller::diagram(state, snap, p, true, 440.0);
        left = left.child(
            col()
                .w_full()
                .center()
                .gap(4.0)
                .padding(8.0)
                .child(diagram)
                .child(
                    row()
                        .center()
                        .h(22.0)
                        .px(10.0)
                        .radius(11.0)
                        .fill(p.bg.alpha(0.8))
                        .border(1.0, p.border)
                        .child(
                            text("点击 / 拖动 · J K L ; 面键 · Q E 肩键 · 方向键 · W S 扳机 · C 连接/断开")
                                .font(TextStyle::new(9.5, 500.0).lh(13.0).tracking(0.9).mono())
                                .color(p.text_dim)
                                .wrap()
                                .max_w(420.0)
                                .align(rune::Align::Center),
                        ),
                )
                .pb(6.0),
        );
    } else {
        let mut cta = col()
            .w_full()
            .grow(1.0)
            .min_h(320.0)
            .center()
            .gap(8.0)
            .padding(24.0)
            .on_press(|s: &mut Cool, tx: &mut Tx| {
                s.sim_connect_toggle();
                tx.instant();
            });
        cta = cta
            .child(
                el()
                    .size(56.0, 56.0)
                    .center()
                    .radius(12.0)
                    .fill(p.accent.alpha(0.1))
                    .border(1.0, p.accent.alpha(0.25))
                    .child(icon(&icons::GAMEPAD_2, 28.0).color(p.accent)),
            )
            .child(text("连接一只虚拟手柄").font(theme::H3).color(p.text))
            .child(
                text("连接后可以用鼠标点击手柄，也可以用键盘：J / K / L / ; 是四个面键，Q / E 是肩键，方向键是十字键，W / S 是扳机。")
                    .font(theme::SMALL)
                    .color(p.text_muted)
                    .wrap()
                    .max_w(390.0)
                    .center()
                    .align(rune::Align::Center),
            );
        left = left.child(cta);
    }

    let outputs = engine_outputs_panel(snap, p);
    let hits = hit_bindings_panel(snap, p);
    let readings = readings_panel(snap, p);
    let right = col()
        .w(280.0)
        .gap(16.0)
        .child(outputs)
        .child(hits)
        .child(readings);

    col().w_full().gap(16.0).child(header).child(
        row()
            .w_full()
            .gap(16.0)
            .items_start()
            .child(left)
            .child(right),
    )
}

fn engine_outputs_panel(snap: &Snapshot, p: &Palette) -> El {
    let mut body = col().w_full();
    if snap.sim.outputs.is_empty() {
        body = body.child(
            col()
                .w_full()
                .px(12.0)
                .py(22.0)
                .center()
                .radius(6.0)
                .border(1.0, p.border)
                .child(
                    text("按下按键后，这里会列出映射产出的键盘或鼠标事件。")
                        .font(theme::SMALL)
                        .color(p.text_dim)
                        .wrap()
                        .align(rune::Align::Center),
                ),
        );
    } else {
        let mut rows = col().w_full().gap(2.0).max_h(210.0).scroll(ScrollSpec {
            stick_bottom: false,
        });
        for (index, output) in snap.sim.outputs.iter().enumerate() {
            rows = rows.child(
                row()
                    .w_full()
                    .center_y()
                    .justify_between()
                    .gap(8.0)
                    .px(6.0)
                    .py(3.0)
                    .radius(3.0)
                    .fill(if index % 2 == 1 {
                        p.card_soft
                    } else {
                        Color::TRANSPARENT
                    })
                    .child(
                        text(output.label.clone())
                            .font(theme::MONO_SMALL)
                            .color(p.text_muted)
                            .grow(1.0)
                            .min_w(0.0)
                            .truncate(),
                    )
                    .child(
                        text(labels::format_time(output.at_ms))
                            .font(theme::MONO_SMALL)
                            .color(p.text_dim),
                    ),
            );
        }
        body = body.child(rows);
    }
    side_panel(p, "引擎输出", "本该注入的键鼠事件（仅记录）", None, body)
}

fn hit_bindings_panel(snap: &Snapshot, p: &Palette) -> El {
    let mut body = col().w_full().gap(4.0);
    if snap.bindings.is_empty() {
        body = body.child(
            col()
                .w_full()
                .px(12.0)
                .py(18.0)
                .center()
                .radius(6.0)
                .border(1.0, p.border)
                .child(
                    text("还没有映射。去添加一条，再回来按对应的按键。")
                        .font(theme::SMALL)
                        .color(p.text_dim)
                        .wrap()
                        .align(rune::Align::Center),
                ),
        );
    } else {
        for binding in &snap.bindings {
            let active = snap.sim.hit.contains(&binding.index);
            body = body.child(
                row()
                    .w_full()
                    .center_y()
                    .gap(7.0)
                    .px(8.0)
                    .py(5.0)
                    .radius(4.0)
                    .fill(if active {
                        p.accent.alpha(0.05)
                    } else {
                        p.card.alpha(0.35)
                    })
                    .border(
                        1.0,
                        if active {
                            p.accent.alpha(0.4)
                        } else {
                            p.border
                        },
                    )
                    .child(dot(if active { p.accent } else { p.border_strong }, 5.0))
                    .child(
                        text(source_text(&binding.source_label))
                            .font(theme::SMALL_MED)
                            .color(p.text)
                            .truncate()
                            .min_w(0.0),
                    )
                    .child(text("→").font(theme::MONO_SMALL).color(p.text_dim))
                    .child(
                        text(target_text(&binding.target_label))
                            .font(theme::SMALL)
                            .color(p.text)
                            .grow(1.0)
                            .min_w(0.0)
                            .truncate(),
                    ),
            );
        }
    }
    side_panel(p, "命中的映射", "当前被虚拟手柄满足的输入", None, body)
}

fn readings_panel(snap: &Snapshot, p: &Palette) -> El {
    let pad = &snap.pad;
    let connected = snap.pad.connected;
    let rows: [(&str, String); 5] = [
        ("buttons", format!("0x{:04X}", pad.buttons)),
        ("lt / rt", format!("{} / {}", pad.lt, pad.rt)),
        ("left", format!("{}, {}", pad.lx, pad.ly)),
        ("right", format!("{}, {}", pad.rx, pad.ry)),
        (
            "设备",
            if connected {
                snap.device.clone().unwrap_or_else(|| "Xbox".into())
            } else {
                "—".into()
            },
        ),
    ];
    let mut body = col().w_full().gap(5.0);
    for (label, value) in rows {
        body = body.child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .gap(8.0)
                .child(text(label).font(theme::MONO_SMALL).color(p.text_dim))
                .child(
                    text(value)
                        .font(theme::MONO_SMALL)
                        .color(p.text)
                        .truncate()
                        .min_w(0.0),
                ),
        );
    }
    side_panel(p, "当前读数", "", None, body)
}

fn side_panel(p: &Palette, title: &str, subtitle: &str, extra: Option<El>, body: El) -> El {
    let mut head = row()
        .w_full()
        .items_start()
        .justify_between()
        .gap(8.0)
        .child(
            col()
                .gap(1.0)
                .min_w(0.0)
                .child(text(title.to_string()).font(theme::H3).color(p.text))
                .child(
                    text(subtitle.to_string())
                        .font(theme::SMALL)
                        .color(p.text_dim)
                        .wrap(),
                ),
        );
    if let Some(extra) = extra {
        head = head.child(extra);
    }
    col()
        .w_full()
        .padding(16.0)
        .gap(10.0)
        .radius(6.0)
        .border(1.0, p.border)
        .fill(p.card)
        .child(head)
        .child(body)
}

// --------------------------------------------------------- settings page

fn settings_page(state: &Cool, snap: &Snapshot, p: &Palette) -> El {
    let header = page_header(
        p,
        "PREFERENCES",
        "设置",
        "管理后台运行、开机启动，以及用长按手势开关映射。",
        vec![],
    );

    let autostart = snap.autostart;
    let mut startup = col()
        .key("startup-card")
        .grow(1.0)
        .min_h(300.0)
        .padding(16.0)
        .gap(14.0)
        .radius(6.0)
        .border(1.0, p.border)
        .fill(p.card);
    startup = startup
        .child(
            col()
                .gap(2.0)
                .child(text("后台与启动").font(theme::H2).color(p.text))
                .child(
                    text("关闭配置窗口后，托盘图标与映射会继续运行。")
                        .font(theme::SMALL)
                        .color(p.text_dim)
                        .wrap(),
                ),
        )
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .gap(12.0)
                .padding(0.0)
                .border_sides([0.0, 0.0, 1.0, 0.0], p.border)
                .pb(14.0)
                .child(
                    col()
                        .gap(2.0)
                        .child(text("登录时自动启动").font(theme::SMALL_MED).color(p.text))
                        .child(
                            text("登录后直接进入托盘，不弹出窗口。")
                                .font(theme::SMALL)
                                .color(p.text_muted)
                                .wrap(),
                        ),
                )
                .child(
                    switch(autostart, !state.autostart_busy)
                        .key("autostart-switch")
                        .label("登录时自动启动")
                        .on_press(move |s: &mut Cool, tx: &mut Tx| {
                            s.set_autostart(!autostart);
                            tx.instant();
                        }),
                ),
        )
        .child(
            col().gap(4.0).child(kicker("配置文件", p.text_dim)).child(
                el().w_full()
                    .px(12.0)
                    .py(10.0)
                    .radius(6.0)
                    .fill(p.bg.alpha(0.4))
                    .border(1.0, p.border)
                    .child({
                        // CSS used `break-all`; Rune text wraps at whitespace only,
                        // so split the path into fixed-width lines ourselves.
                        let mut lines = col().gap(0.0);
                        let chars: Vec<char> = snap.config_path.chars().collect();
                        let mut start = 0;
                        while start < chars.len() {
                            let end = (start + 44).min(chars.len());
                            lines = lines.child(
                                text(chars[start..end].iter().collect::<String>())
                                    .font(theme::MONO_SMALL)
                                    .color(p.text_dim),
                            );
                            start = end;
                        }
                        lines
                    }),
            ),
        )
        .child(el().grow(1.0))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    button(
                        "关闭窗口",
                        Some(&icons::DOOR_CLOSED),
                        ButtonKind::Outline,
                        true,
                        true,
                    )
                    .key("close-window")
                    .on_press(|_s: &mut Cool, tx: &mut Tx| {
                        tx.close_window();
                    }),
                )
                .child(
                    button(
                        "退出应用",
                        Some(&icons::POWER),
                        ButtonKind::Outline,
                        true,
                        true,
                    )
                    .key("quit-app")
                    .on_press(|s: &mut Cool, tx: &mut Tx| {
                        s.shared.with(|state, injector| state.shutdown(injector));
                        tx.quit();
                    }),
                ),
        );

    let combo = snap
        .toggle_combo
        .map(|_| {
            snap.toggle_combo_label
                .as_deref()
                .map(source_text)
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "未设置".into())
        })
        .unwrap_or_else(|| "未设置".into());
    let has_combo = snap.toggle_combo.is_some();
    let mut gesture = col()
        .key("gesture-card")
        .grow(1.0)
        .min_h(300.0)
        .padding(16.0)
        .gap(10.0)
        .radius(6.0)
        .border(1.0, p.border)
        .fill(p.card);
    gesture = gesture
        .child(
            col()
                .gap(2.0)
                .child(text("按住切换").font(theme::H2).color(p.text))
                .child(
                    text("设置一个手柄组合，按住 2 秒即可开启或暂停映射。")
                        .font(theme::SMALL)
                        .color(p.text_dim)
                        .wrap(),
                ),
        )
        .child(
            text(combo)
                .font(TextStyle::new(23.0, 600.0).lh(30.0))
                .color(p.accent)
                .mt(2.0),
        )
        .child(
            text("映射暂停时也能触发。建议选择正常游戏中不会按到的组合。")
                .font(theme::SMALL)
                .color(p.text_muted)
                .wrap()
                .max_w(360.0),
        )
        .child(el().grow(1.0))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    button(
                        "设置手势",
                        Some(&icons::TIMER),
                        ButtonKind::Primary,
                        true,
                        true,
                    )
                    .key("set-gesture")
                    .on_press(|s: &mut Cool, tx: &mut Tx| {
                        s.start_wizard(CaptureKind::Toggle);
                        tx.instant();
                    }),
                )
                .child(
                    button("清除", None, ButtonKind::Outline, true, has_combo)
                        .key("clear-gesture")
                        .on_press(|s: &mut Cool, tx: &mut Tx| {
                            s.set_toggle_combo(None);
                            tx.instant();
                        }),
                ),
        );

    col().w_full().gap(16.0).child(header).child(
        row()
            .w_full()
            .gap(16.0)
            .items_stretch()
            .child(startup)
            .child(gesture),
    )
}

// -------------------------------------------------------------- wizard

fn wizard_layer(state: &Cool, snap: &Snapshot, p: &Palette) -> El {
    let w = &state.wizard;
    let is_binding = w.kind == CaptureKind::Binding;
    let source_step = w.step == WizardStep::Source;
    let connected = snap.pad.connected;
    let editable = w.held.is_empty() && !w.finishing;

    let title = match (w.kind, w.step) {
        (CaptureKind::Toggle, _) => "按住切换手势",
        (CaptureKind::Binding, WizardStep::Source) => "按下一个手柄输入",
        (CaptureKind::Binding, WizardStep::Target) => "选择输出",
    };
    let description = match (w.kind, w.step) {
        (CaptureKind::Toggle, _) => "按住手柄组合 2 秒即可切换映射。",
        (CaptureKind::Binding, WizardStep::Source) => {
            "按住多个按键可组成组合，全部松开后进入下一步。"
        }
        (CaptureKind::Binding, WizardStep::Target) => &format!(
            "来自 {} 的输入将发送到所选按键或鼠标操作。",
            if w.source_label.is_empty() {
                "手柄"
            } else {
                &w.source_label
            }
        ),
    };
    let live_kicker = match (w.kind, w.step) {
        (CaptureKind::Toggle, _) => "按住 2 秒".to_string(),
        (CaptureKind::Binding, WizardStep::Source) => "手柄输入".to_string(),
        (CaptureKind::Binding, WizardStep::Target) => {
            format!("输出 · 来自 {}", w.source_label)
        }
    };

    let live_text;
    let mut live_hint;
    let mut live_warning = false;
    let live_waiting;
    if w.kind == CaptureKind::Binding && w.step == WizardStep::Target {
        let labels: Vec<String> = w.keys.iter().map(|code| labels::key_label(code)).collect();
        live_text = if labels.is_empty() {
            "请按下按键…".to_string()
        } else {
            labels.join(" + ")
        };
        live_waiting = labels.is_empty();
        live_hint = if w.finishing {
            "正在保存…".to_string()
        } else if snap.capture.active {
            "松开全部按键以保存。".to_string()
        } else {
            live_warning = true;
            "捕获已停止，请取消后重试。".to_string()
        };
    } else {
        let mask = if connected { snap.pad.buttons } else { 0 };
        live_text = if !connected {
            "未连接手柄".to_string()
        } else if mask != 0 {
            buttons_text(mask)
        } else {
            "等待手柄输入…".to_string()
        };
        live_waiting = mask == 0;
        live_hint = if w.kind == CaptureKind::Toggle {
            "松开所有按键以确认手势。".to_string()
        } else {
            "松开所有按键以确认输入。".to_string()
        };
        if !connected {
            live_hint = "连接手柄后即可继续。".to_string();
        } else if !snap.capture.active {
            live_warning = true;
            live_hint = "捕获已停止，请取消后重试。".to_string();
        }
    }

    let mut dialog = col()
        .key("wizard-dialog")
        .role("dialog")
        .label(title)
        .w(620.0)
        .padding(20.0)
        .gap(12.0)
        .radius(8.0)
        .fill(p.card_soft)
        .border(1.0, p.border_strong)
        .shadow(16.0, 40.0, p.shadow)
        .modal_tx(true, |s: &mut Cool, tx: &mut Tx| {
            s.cancel_wizard();
            tx.instant();
        })
        .child(
            text(title)
                .font(TextStyle::new(17.0, 600.0).lh(22.0))
                .color(p.text),
        )
        .child(
            text(description.to_string())
                .font(theme::BODY)
                .color(p.text_muted)
                .wrap(),
        );

    if is_binding {
        let source_color = if source_step { p.accent } else { p.text_dim };
        let target_color = if source_step { p.text_dim } else { p.accent };
        dialog = dialog.child(
            row()
                .center_y()
                .gap(8.0)
                .h(20.0)
                .child(
                    row()
                        .center_y()
                        .gap(5.0)
                        .child(dot(source_color, 5.0))
                        .child(text("手柄输入").font(theme::MONO_LABEL).color(source_color)),
                )
                .child(el().w(32.0).h(1.0).fill(p.border))
                .child(
                    row()
                        .center_y()
                        .gap(5.0)
                        .child(dot(target_color, 5.0))
                        .child(text("键鼠输出").font(theme::MONO_LABEL).color(target_color)),
                ),
        );
    }

    dialog = dialog.child(
        col()
            .w_full()
            .min_h(150.0)
            .center()
            .gap(4.0)
            .padding(20.0)
            .radius(6.0)
            .fill(if live_waiting {
                p.bg.alpha(0.35)
            } else {
                p.accent.alpha(0.05)
            })
            .border(
                1.0,
                if live_waiting {
                    p.border
                } else {
                    p.accent.alpha(0.5)
                },
            )
            .child(kicker(live_kicker, p.text_dim))
            .child(
                text(live_text.clone())
                    .font(if live_waiting {
                        TextStyle::new(17.0, 500.0).lh(22.0)
                    } else {
                        TextStyle::new(25.0, 600.0).lh(32.0)
                    })
                    .color(if live_waiting { p.text_dim } else { p.accent })
                    .wrap()
                    .align(rune::Align::Center),
            )
            .child(
                text(live_hint.clone())
                    .font(theme::SMALL)
                    .color(if live_warning {
                        p.warning
                    } else {
                        p.text_muted
                    })
                    .wrap()
                    .align(rune::Align::Center),
            ),
    );

    if is_binding && source_step {
        dialog = dialog.child(kicker("或选择摇杆 / 扳机", p.text_dim));
        let mut choices = row().gap(6.0);
        for (label, source) in [
            ("右摇杆", Source::RightStick),
            ("LT", Source::Lt),
            ("RT", Source::Rt),
        ] {
            choices = choices.child(
                button(label, None, ButtonKind::Outline, true, true).on_press(
                    move |s: &mut Cool, tx: &mut Tx| {
                        s.choose_analog(source);
                        tx.instant();
                    },
                ),
            );
        }
        dialog = dialog.child(choices);
    } else if is_binding && w.step == WizardStep::Target {
        let mut keys_area = col().w_full().gap(6.0);
        if w.keys.is_empty() {
            keys_area = keys_area.child(
                text("还没有按键，请按下按键或使用手动选键。")
                    .font(theme::SMALL)
                    .color(p.text_dim),
            );
        } else {
            for chunk in w.keys.chunks(4) {
                let mut line = row().w_full().gap(6.0);
                for code in chunk {
                    let code2 = code.clone();
                    let label = labels::key_label(code);
                    let mut chip = row()
                        .h(26.0)
                        .pl(7.0)
                        .pr(4.0)
                        .center_y()
                        .gap(4.0)
                        .radius(4.0)
                        .fill(p.accent.alpha(0.10))
                        .border(1.0, p.accent.alpha(0.30))
                        .child(
                            text(label)
                                .font(theme::SMALL_MED)
                                .color(p.accent)
                                .a11y_hidden(),
                        );
                    if editable {
                        chip = chip.child(icon_button(&icons::X, "移除按键", 18.0).on_press(
                            move |s: &mut Cool, tx: &mut Tx| {
                                s.wizard.keys.retain(|candidate| candidate != &code2);
                                tx.instant();
                            },
                        ));
                    }
                    line = line.child(chip);
                }
                keys_area = keys_area.child(line);
            }
        }
        dialog = dialog.child(keys_area);

        dialog = dialog.child(kicker("或直接选择输出", p.text_dim));
        let quick = labels::quick_targets();
        for chunk in quick.chunks(3) {
            let mut line = row().w_full().gap(6.0);
            for (label, target, needs_right_stick) in chunk {
                let enabled =
                    !(*needs_right_stick && w.source != Some(Source::RightStick)) && !w.finishing;
                let target = target.clone();
                line = line.child(
                    button(*label, None, ButtonKind::Outline, true, enabled).on_press(
                        move |s: &mut Cool, tx: &mut Tx| {
                            s.finish_binding(target.clone());
                            tx.instant();
                        },
                    ),
                );
            }
            dialog = dialog.child(line);
        }

        let manual_label = if w.manual_open {
            "收起手动选键"
        } else {
            "手动选键"
        };
        dialog = dialog.child(
            button(manual_label, None, ButtonKind::Ghost, true, !w.finishing).on_press(
                |s: &mut Cool, tx: &mut Tx| {
                    s.wizard.manual_open = !s.wizard.manual_open;
                    tx.instant();
                },
            ),
        );
        if w.manual_open {
            let catalog = cool_gamepad_core::keys::catalog();
            let mut list = col().w_full().gap(4.0).max_h(160.0).scroll(ScrollSpec {
                stick_bottom: false,
            });
            for chunk in catalog.chunks(2) {
                let mut line = row().w_full().gap(4.0);
                for key in chunk {
                    let code = key.code.clone();
                    let mut compact = el()
                        .grow(1.0)
                        .min_w(0.0)
                        .h(24.0)
                        .px(6.0)
                        .center_y()
                        .radius(4.0)
                        .fill(p.bg.alpha(0.35))
                        .hover(p.hover)
                        .focusable(true)
                        .role("button")
                        .label(key.label.clone())
                        .child(
                            text(key.label.clone())
                                .font(theme::SMALL)
                                .color(p.text_muted)
                                .truncate()
                                .a11y_hidden(),
                        );
                    compact = compact.on_press(move |s: &mut Cool, tx: &mut Tx| {
                        if s.wizard.keys.iter().any(|k| k == &code) {
                            return;
                        }
                        if s.wizard.keys.len() >= 8 {
                            s.toast_err("一条映射最多发送 8 个按键。");
                            return;
                        }
                        s.wizard.keys.push(code.clone());
                        tx.instant();
                    });
                    line = line.child(compact);
                }
                list = list.child(line);
            }
            dialog = dialog.child(list);
            dialog = dialog.child(
                button(
                    "使用这些按键",
                    None,
                    ButtonKind::Primary,
                    true,
                    !w.keys.is_empty() && !w.finishing,
                )
                .on_press(|s: &mut Cool, tx: &mut Tx| {
                    let codes = s.wizard.keys.clone();
                    let keys: Vec<KeyCode> = codes
                        .iter()
                        .filter_map(|code| labels::key_code(code))
                        .collect();
                    if keys.len() == codes.len() && !keys.is_empty() {
                        s.finish_binding(Target::Keys { keys });
                    }
                    tx.instant();
                }),
            );
        }
    }

    let footer_hint = match (w.kind, w.step) {
        (CaptureKind::Toggle, _) => "映射暂停时同样有效。请选择正常游戏中不会按到的组合。",
        (CaptureKind::Binding, WizardStep::Source) => {
            "摇杆和扳机适合搭配鼠标移动、滚轮向上 / 向下。"
        }
        _ => "Esc 也可以作为输出按键。要放弃请点“取消”。",
    };
    dialog = dialog.child(
        row()
            .w_full()
            .center_y()
            .justify_between()
            .gap(12.0)
            .child(
                text(footer_hint)
                    .font(TextStyle::new(10.5, 400.0).lh(15.0))
                    .color(p.text_dim)
                    .wrap()
                    .max_w(430.0),
            )
            .child(
                button("取消", None, ButtonKind::Ghost, true, !w.finishing).on_press(
                    |s: &mut Cool, tx: &mut Tx| {
                        s.cancel_wizard();
                        tx.instant();
                    },
                ),
            ),
    );

    el().key("wizard-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(Color::BLACK.alpha(0.5))
        .child(dialog)
}

// ----------------------------------------------------------- key handling

fn sim_shortcut_code(code: &str) -> Option<ButtonShortcut> {
    Some(match code {
        "KeyJ" => ButtonShortcut::Button(BTN_A),
        "KeyK" => ButtonShortcut::Button(labels::BTN_B),
        "KeyL" => ButtonShortcut::Button(labels::BTN_X),
        "Semicolon" => ButtonShortcut::Button(labels::BTN_Y),
        "KeyQ" => ButtonShortcut::Button(labels::BTN_LEFT_SHOULDER),
        "KeyE" => ButtonShortcut::Button(labels::BTN_RIGHT_SHOULDER),
        "ArrowUp" => ButtonShortcut::Button(labels::BTN_DPAD_UP),
        "ArrowDown" => ButtonShortcut::Button(labels::BTN_DPAD_DOWN),
        "ArrowLeft" => ButtonShortcut::Button(labels::BTN_DPAD_LEFT),
        "ArrowRight" => ButtonShortcut::Button(labels::BTN_DPAD_RIGHT),
        "Enter" => ButtonShortcut::Button(labels::BTN_START),
        "Backspace" => ButtonShortcut::Button(labels::BTN_BACK),
        "KeyW" => ButtonShortcut::Trigger(SimTrigger::Lt),
        "KeyS" => ButtonShortcut::Trigger(SimTrigger::Rt),
        _ => return None,
    })
}

enum ButtonShortcut {
    Button(u16),
    Trigger(SimTrigger),
}

fn wizard_is_capturing_keys(state: &Cool) -> bool {
    state.wizard.open
        && state.wizard.kind == CaptureKind::Binding
        && state.wizard.step == WizardStep::Target
        && !state.wizard.finishing
}

/// App-wide key capture: first the wizard's target step, then the virtual pad
/// shortcuts (the same ones the Vue `useSimShortcuts` layer handled).
pub fn on_key_capture(state: &mut Cool, event: &rune::KeyEvent, tx: &mut Tx) -> bool {
    let Some(code) = labels::key_code_from_event(event) else {
        return false;
    };

    if wizard_is_capturing_keys(state) {
        if state.wizard.held.iter().any(|c| c == code) {
            return true;
        }
        if labels::key_code(code)
            .and_then(|key| key.native())
            .is_none()
        {
            state.toast_err(format!("暂不支持按键“{code}”。"));
            return true;
        }
        state.wizard.held.push(code.to_string());
        if !state.wizard.keys.iter().any(|c| c == code) {
            if state.wizard.keys.len() < 8 {
                state.wizard.keys.push(code.to_string());
            } else {
                state.toast_err("一条映射最多发送 8 个按键。");
            }
        }
        return true;
    }

    if event.mods.cmd || event.mods.ctrl || event.mods.alt {
        return false;
    }

    if code == "KeyC" {
        if state.sim_held.contains(code) {
            return true;
        }
        let snapshot = state.snapshot();
        if !snapshot.sim.active && state.page != Page::Test {
            return false;
        }
        state.sim_held.insert(code.to_string());
        state.sim_connect_toggle();
        tx.instant();
        return true;
    }

    let snapshot = state.snapshot();
    if !snapshot.sim.active {
        return false;
    }
    let Some(shortcut) = sim_shortcut_code(code) else {
        return false;
    };
    if state.sim_held.contains(code) {
        return true;
    }
    state.sim_held.insert(code.to_string());
    match shortcut {
        ButtonShortcut::Button(bit) => state.sim_button(bit, true),
        ButtonShortcut::Trigger(trigger) => state.sim_trigger(trigger, 255),
    }
    tx.instant();
    true
}

pub fn on_key_up_capture(state: &mut Cool, event: &rune::KeyEvent, tx: &mut Tx) -> bool {
    let Some(code) = labels::key_code_from_event(event) else {
        return false;
    };

    if state.sim_held.remove(code) {
        if let Some(shortcut) = sim_shortcut_code(code) {
            match shortcut {
                ButtonShortcut::Button(bit) => state.sim_button(bit, false),
                ButtonShortcut::Trigger(trigger) => state.sim_trigger(trigger, 0),
            }
            tx.instant();
        }
        return true;
    }

    if wizard_is_capturing_keys(state) {
        let was_held = state.wizard.held.iter().any(|c| c == code);
        if !was_held {
            return true;
        }
        state.wizard.held.retain(|c| c != code);
        if state.wizard.held.is_empty() && !state.wizard.keys.is_empty() {
            let keys: Vec<KeyCode> = state
                .wizard
                .keys
                .iter()
                .filter_map(|code| labels::key_code(code))
                .collect();
            if !keys.is_empty() {
                state.finish_binding(Target::Keys { keys });
            }
        }
        return true;
    }

    false
}

// --------------------------------------------------------------- overlays

fn toast_layer(state: &Cool, p: &Palette) -> El {
    let mut region = col()
        .key("toast-region")
        .pin(None, None, Some(24.0), Some(24.0))
        .gap(8.0);
    for toast in &state.toasts {
        let color = match toast.kind {
            ToastKind::Success => p.success,
            ToastKind::Error => p.danger,
            ToastKind::Info => p.accent,
        };
        let glyph = match toast.kind {
            ToastKind::Success => &icons::CHECK,
            ToastKind::Error => &icons::TRIANGLE_ALERT,
            ToastKind::Info => &icons::CIRCLE_ALERT,
        };
        let mut body = col().gap(2.0).child(
            text(toast.title.clone())
                .font(theme::SMALL_MED)
                .color(p.text),
        );
        if let Some(desc) = &toast.description {
            body = body.child(
                text(desc.clone())
                    .font(theme::SMALL)
                    .color(p.text_muted)
                    .wrap(),
            );
        }
        region = region.child(
            row()
                .key(format!("toast-{}", toast.id))
                .role("status")
                .w(320.0)
                .gap(9.0)
                .px(12.0)
                .py(10.0)
                .radius(6.0)
                .fill(p.card_soft)
                .border(1.0, p.border_strong)
                .shadow(8.0, 20.0, p.shadow)
                .child(icon(glyph, 16.0).color(color))
                .child(body),
        );
    }
    region
}

// ------------------------------------------------------------------ scenes

fn scene_mappings(s: &mut Cool) {
    s.page = Page::Mappings;
}

fn scene_input(s: &mut Cool) {
    s.page = Page::Input;
}

fn scene_test(s: &mut Cool) {
    s.page = Page::Test;
}

fn scene_settings(s: &mut Cool) {
    s.page = Page::Settings;
}

fn scene_demo(s: &mut Cool) {
    s.page = Page::Mappings;
    s.shared.with(|state, _| {
        state.disable_persist();
        let _ = state.set_binding(Source::RightStick, Target::MouseMove);
        let _ = state.set_binding(Source::Lt, Target::WheelDown);
        let _ = state.set_binding(Source::Rt, Target::WheelUp);
        let _ = state.set_binding(
            Source::Buttons { mask: BTN_A },
            Target::Keys {
                keys: vec![KeyCode::ControlLeft, KeyCode::KeyK],
            },
        );
    });
}

fn scene_input_demo(s: &mut Cool) {
    s.page = Page::Input;
    let now = Instant::now();
    s.shared.with(|state, _| {
        state.disable_persist();
        let _ = state.sim_connect();
        let _ = state.sim_buttons(
            cool_gamepad_core::input::BTN_A
                | cool_gamepad_core::input::BTN_X
                | cool_gamepad_core::input::BTN_RIGHT_SHOULDER,
            now,
        );
        let _ = state.sim_trigger(SimTrigger::Lt, 190, now);
        let _ = state.sim_stick(SimStick::Left, 14000, -9000, now);
        let _ = state.sim_stick(SimStick::Right, 17000, 7000, now);
    });
}

fn scene_test_demo(s: &mut Cool) {
    s.page = Page::Test;
    let now = Instant::now();
    s.shared.with(|state, _| {
        state.disable_persist();
        let _ = state.set_binding(Source::RightStick, Target::MouseMove);
        let _ = state.set_binding(Source::Lt, Target::WheelDown);
        let _ = state.set_binding(Source::Rt, Target::WheelUp);
        let _ = state.set_binding(
            Source::Buttons {
                mask: cool_gamepad_core::input::BTN_A,
            },
            Target::Keys {
                keys: vec![KeyCode::Space],
            },
        );
        let _ = state.set_binding(
            Source::Buttons {
                mask: cool_gamepad_core::input::BTN_X,
            },
            Target::Keys {
                keys: vec![KeyCode::ControlLeft, KeyCode::KeyK],
            },
        );
        let _ = state.sim_connect();
        let _ = state.sim_stick(SimStick::Right, 17000, 7000, now);
        let _ = state.sim_trigger(SimTrigger::Lt, 190, now);
        let _ = state.sim_buttons(
            cool_gamepad_core::input::BTN_A | cool_gamepad_core::input::BTN_X,
            now,
        );
    });
}

fn scene_wizard(s: &mut Cool) {
    s.page = Page::Mappings;
    s.shared.with(|state, _| {
        state.disable_persist();
        let _ = state.sim_connect();
    });
    s.start_wizard(CaptureKind::Binding);
}

fn scene_wizard_target(s: &mut Cool) {
    s.page = Page::Mappings;
    s.shared.with(|state, _| {
        state.disable_persist();
        let _ = state.sim_connect();
    });
    s.start_wizard(CaptureKind::Binding);
    s.choose_analog(Source::RightStick);
    s.wizard
        .keys
        .extend(["ControlLeft".to_string(), "KeyK".to_string()]);
}

fn scene_settings_demo(s: &mut Cool) {
    s.page = Page::Settings;
    s.shared.with(|state, _| {
        state.disable_persist();
    });
    s.set_toggle_combo(Some(BTN_A | labels::BTN_B));
}

pub static SCENES: &[(&str, fn(&mut Cool))] = &[
    ("mappings", scene_mappings),
    ("input", scene_input),
    ("test", scene_test),
    ("settings", scene_settings),
    ("demo", scene_demo),
    ("input-demo", scene_input_demo),
    ("test-demo", scene_test_demo),
    ("wizard", scene_wizard),
    ("wizard-target", scene_wizard_target),
    ("settings-demo", scene_settings_demo),
];
