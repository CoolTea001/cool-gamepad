//! Small hand-built controls matching the original Nuxt UI / Tailwind look.

use rune::tok::motion;
use rune::{el, icon, row, text, Color, El, Icon, TextStyle};

use super::theme::{self, Palette};

#[derive(Clone, Copy)]
pub enum ButtonKind {
    Primary,
    Outline,
    Ghost,
}

/// A labelled button with the old app's outline/primary/ghost looks.
pub fn button(
    label: impl Into<String>,
    glyph: Option<&'static Icon>,
    kind: ButtonKind,
    small: bool,
    enabled: bool,
) -> El {
    let p = theme::palette();
    let label = label.into();
    let ink = match kind {
        ButtonKind::Primary => p.accent_ink,
        ButtonKind::Outline => p.text,
        ButtonKind::Ghost => p.text_muted,
    };
    let fill = match kind {
        ButtonKind::Primary => p.accent,
        ButtonKind::Outline => Color::TRANSPARENT,
        ButtonKind::Ghost => Color::TRANSPARENT,
    };
    let border = match kind {
        ButtonKind::Primary => p.accent,
        ButtonKind::Outline => p.border_strong,
        ButtonKind::Ghost => Color::TRANSPARENT,
    };
    let hover = match kind {
        ButtonKind::Primary => Color::WHITE.alpha(0.1),
        _ => p.hover,
    };
    let style = if small {
        TextStyle::new(11.5, 500.0).lh(15.0)
    } else {
        theme::BUTTON
    };
    let mut content = row().center_y().gap(6.0);
    if let Some(glyph) = glyph {
        content = content.child(icon(glyph, if small { 14.0 } else { 15.0 }).color(ink));
    }
    content = content.child(text(label.clone()).font(style).color(ink).a11y_hidden());
    el().role("button")
        .label(label)
        .focusable(enabled)
        .disabled(!enabled)
        .h(if small { 28.0 } else { 34.0 })
        .px(if small { 10.0 } else { 12.0 })
        .center()
        .radius(6.0)
        .fill(fill)
        .border(1.0, border)
        .hover(hover)
        .press(p.press)
        .opacity(if enabled { 1.0 } else { 0.42 })
        .child(content)
}

pub fn icon_button(glyph: &'static Icon, label: &'static str, size: f32) -> El {
    let p = theme::palette();
    el().role("button")
        .label(label)
        .focusable(true)
        .size(size, size)
        .center()
        .radius(size / 2.0)
        .fill(Color::TRANSPARENT)
        .hover(p.hover)
        .press(p.press)
        .child(icon(glyph, 16.0).color(p.text_muted))
}

pub fn switch(on: bool, enabled: bool) -> El {
    let p = theme::palette();
    let (w, h, k) = (38.0_f32, 22.0_f32, 18.0_f32);
    let inset = (h - k) / 2.0;
    el().role("switch")
        .label("启用或暂停全部映射")
        .checked(on)
        .focusable(enabled)
        .disabled(!enabled)
        .size(w, h)
        .radius(h / 2.0)
        .fill(if on {
            p.accent
        } else {
            Color::WHITE.alpha(0.12)
        })
        .motion(motion::SNAPPY)
        .opacity(if enabled { 1.0 } else { 0.45 })
        .child(
            el().size(k, k)
                .absolute(if on { w - k - inset } else { inset }, inset)
                .radius(k / 2.0)
                .fill(Color::srgb(0xf5f3ec))
                .shadow(1.0, 3.0, p.shadow)
                .shadow(0.0, 0.5, Color::BLACK.alpha(0.3)),
        )
}

pub fn card(p: &Palette) -> El {
    el().w_full().fill(p.card).radius(6.0).border(1.0, p.border)
}

pub fn dot(color: Color, size: f32) -> El {
    el().size(size, size)
        .radius(size / 2.0)
        .fill(color)
        .a11y_hidden()
}

/// Small uppercase mono label used for the "CONTROLLER / APP / BINDINGS" headings.
pub fn kicker(value: impl Into<String>, color: Color) -> El {
    text(value.into()).font(theme::MONO_LABEL).color(color)
}

pub fn badge(value: impl Into<String>, p: &Palette) -> El {
    el().h(20.0)
        .px(6.0)
        .center()
        .radius(4.0)
        .border(1.0, p.border)
        .child(
            text(value.into())
                .font(theme::SECTION_NUM)
                .color(p.text_muted)
                .a11y_hidden(),
        )
}

/// Hoverable pill used by the sidebar navigation.
pub fn nav_item(label: &'static str, glyph: &'static Icon, active: bool) -> El {
    let p = theme::palette();
    let ink = if active { p.accent } else { p.text_muted };
    row()
        .role("link")
        .label(label)
        .h(36.0)
        .px(12.0)
        .center_y()
        .gap(10.0)
        .radius(18.0)
        .fill(if active {
            p.accent.alpha(0.1)
        } else {
            Color::TRANSPARENT
        })
        .hover(if active { Color::TRANSPARENT } else { p.hover })
        .focusable(true)
        .child(icon(glyph, 16.0).color(ink))
        .child(
            text(label)
                .font(TextStyle::new(13.0, if active { 500.0 } else { 400.0 }).lh(17.0))
                .color(ink)
                .a11y_hidden(),
        )
}
