//! Ports of `web/src/lib/labels.ts`, now shared directly with the Rust types.

use cool_gamepad_core::input::buttons_label;
use cool_gamepad_core::keys::KeyCode;
use cool_gamepad_core::mapping::{MouseButton, Source, Target};

use crate::icons;
use rune::Icon;

pub use cool_gamepad_core::input::{
    BTN_A, BTN_B, BTN_BACK, BTN_DPAD_DOWN, BTN_DPAD_LEFT, BTN_DPAD_RIGHT, BTN_DPAD_UP,
    BTN_LEFT_SHOULDER, BTN_LEFT_THUMB, BTN_RIGHT_SHOULDER, BTN_RIGHT_THUMB, BTN_START, BTN_X,
    BTN_Y,
};

pub const PRESETS: [(&str, &str, &str, Source, Target); 3] = [
    (
        "right-stick-mouse",
        "右摇杆 → 鼠标",
        "推动右摇杆移动指针",
        Source::RightStick,
        Target::MouseMove,
    ),
    (
        "lt-wheel-down",
        "LT → 滚轮向下",
        "按住 LT 向下滚动",
        Source::Lt,
        Target::WheelDown,
    ),
    (
        "rt-wheel-up",
        "RT → 滚轮向上",
        "按住 RT 向上滚动",
        Source::Rt,
        Target::WheelUp,
    ),
];

pub fn source_text(raw: &str) -> String {
    let mut out = raw.to_string();
    for (from, to) in [
        ("Right Stick", "右摇杆"),
        ("D-Pad Up", "十字键↑"),
        ("D-Pad Down", "十字键↓"),
        ("D-Pad Left", "十字键←"),
        ("D-Pad Right", "十字键→"),
        ("Start", "开始"),
        ("Back", "返回"),
        ("None", "无"),
    ] {
        out = out.replace(from, to);
    }
    out
}

pub fn target_text(raw: &str) -> String {
    let mut out = raw.to_string();
    for (from, to) in [
        ("Mouse Move", "鼠标移动"),
        ("Wheel Up", "滚轮向上"),
        ("Wheel Down", "滚轮向下"),
        ("Left Click", "鼠标左键"),
        ("Right Click", "鼠标右键"),
        ("Middle Click", "鼠标中键"),
        ("None", "无"),
    ] {
        out = out.replace(from, to);
    }
    out
}

pub fn buttons_text(mask: u16) -> String {
    let raw = buttons_label(mask);
    if raw.starts_with("Buttons ") {
        format!("按键组合 {}", &raw[8..])
    } else {
        source_text(&raw)
    }
}

pub fn platform_name(platform: &str) -> &str {
    match platform {
        "windows" => "Windows",
        "macos" => "macOS",
        "linux" => "Linux",
        other => other,
    }
}

pub fn key_label(code: &str) -> String {
    KeyCode::ALL
        .iter()
        .find(|key| key.code() == code)
        .map(|key| key.label().to_string())
        .unwrap_or_else(|| code.to_string())
}

pub fn key_code(code: &str) -> Option<KeyCode> {
    KeyCode::ALL.iter().copied().find(|key| key.code() == code)
}

/// Human wording for a key press captured from the host window.
pub fn key_code_from_event(event: &rune::KeyEvent) -> Option<&'static str> {
    use rune::Key;
    match &event.key {
        Key::Text(s) => text_code(s),
        Key::Modifier { modifier, .. } => match modifier {
            rune::Modifier::ShiftLeft => Some("ShiftLeft"),
            rune::Modifier::ShiftRight => Some("ShiftRight"),
            rune::Modifier::ControlLeft => Some("ControlLeft"),
            rune::Modifier::ControlRight => Some("ControlRight"),
            rune::Modifier::AltLeft => Some("AltLeft"),
            rune::Modifier::AltRight => Some("AltRight"),
            rune::Modifier::SuperLeft => Some("MetaLeft"),
            rune::Modifier::SuperRight => Some("MetaRight"),
            _ => None,
        },
        Key::Enter => Some("Enter"),
        Key::Escape => Some("Escape"),
        Key::Tab => Some("Tab"),
        Key::Backspace => Some("Backspace"),
        Key::Delete => Some("Delete"),
        Key::Left => Some("ArrowLeft"),
        Key::Right => Some("ArrowRight"),
        Key::Up => Some("ArrowUp"),
        Key::Down => Some("ArrowDown"),
        Key::Home => Some("Home"),
        Key::End => Some("End"),
        Key::PageUp => Some("PageUp"),
        Key::PageDown => Some("PageDown"),
        _ => None,
    }
}

fn text_code(text: &str) -> Option<&'static str> {
    let mut chars = text.chars();
    let first = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    if first.is_ascii_alphabetic() {
        const LETTERS: [&str; 26] = [
            "KeyA", "KeyB", "KeyC", "KeyD", "KeyE", "KeyF", "KeyG", "KeyH", "KeyI", "KeyJ", "KeyK",
            "KeyL", "KeyM", "KeyN", "KeyO", "KeyP", "KeyQ", "KeyR", "KeyS", "KeyT", "KeyU", "KeyV",
            "KeyW", "KeyX", "KeyY", "KeyZ",
        ];
        let index = (first.to_ascii_uppercase() as u8 - b'A') as usize;
        return Some(LETTERS[index]);
    }
    if first.is_ascii_digit() {
        const DIGITS: [&str; 10] = [
            "Digit0", "Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "Digit6", "Digit7",
            "Digit8", "Digit9",
        ];
        return Some(DIGITS[first.to_digit(10).unwrap_or(0) as usize]);
    }
    Some(match first {
        ' ' => "Space",
        ';' => "Semicolon",
        '\'' => "Quote",
        ',' => "Comma",
        '.' => "Period",
        '/' => "Slash",
        '\\' => "Backslash",
        '[' => "BracketLeft",
        ']' => "BracketRight",
        '-' => "Minus",
        '=' => "Equal",
        '`' => "Backquote",
        _ => return None,
    })
}

pub fn quick_targets() -> Vec<(&'static str, Target, bool)> {
    vec![
        ("鼠标移动", Target::MouseMove, true),
        ("滚轮向上", Target::WheelUp, false),
        ("滚轮向下", Target::WheelDown, false),
        (
            "鼠标左键",
            Target::Mouse {
                button: MouseButton::Left,
            },
            false,
        ),
        (
            "鼠标右键",
            Target::Mouse {
                button: MouseButton::Right,
            },
            false,
        ),
        (
            "鼠标中键",
            Target::Mouse {
                button: MouseButton::Middle,
            },
            false,
        ),
        (
            "空格",
            Target::Keys {
                keys: vec![KeyCode::Space],
            },
            false,
        ),
        (
            "回车",
            Target::Keys {
                keys: vec![KeyCode::Enter],
            },
            false,
        ),
        (
            "Esc",
            Target::Keys {
                keys: vec![KeyCode::Escape],
            },
            false,
        ),
        (
            "Tab",
            Target::Keys {
                keys: vec![KeyCode::Tab],
            },
            false,
        ),
        (
            "退格",
            Target::Keys {
                keys: vec![KeyCode::Backspace],
            },
            false,
        ),
    ]
}

/// Format epoch milliseconds as `HH:MM:SS.mmm` (UTC; the old web build used
/// local time, which is only cosmetic in the trace).
pub fn format_time(ms: u64) -> String {
    let total_ms = ms % 86_400_000;
    let millis = total_ms % 1000;
    let secs = total_ms / 1000;
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60,
        millis
    )
}

pub fn preset_icon(id: &str) -> &'static Icon {
    match id {
        "right-stick-mouse" => &icons::MOVE,
        "lt-wheel-down" => &icons::ARROW_DOWN,
        "rt-wheel-up" => &icons::ARROW_UP,
        _ => &icons::GAMEPAD_2,
    }
}
