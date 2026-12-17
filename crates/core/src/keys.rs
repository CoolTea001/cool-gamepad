//! Platform-neutral physical key identities.
//!
//! The canonical spelling is the W3C `KeyboardEvent.code` value
//! (`KeyA`, `Digit1`, `ControlLeft`, `F1`, ...). The GUI captures these values
//! directly from the WebView, and each platform backend translates them to its
//! own virtual key / keycode when injecting. The v1 config format stored raw
//! Windows virtual-key numbers; `from_legacy_vk` migrates those.

use serde::{Deserialize, Serialize};

macro_rules! define_keys {
    ($( $name:ident => ($label:literal, $vk:expr) ),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum KeyCode {
            $( $name ),*
        }

        impl KeyCode {
            pub const ALL: &'static [KeyCode] = &[$(KeyCode::$name),*];

            /// The W3C `KeyboardEvent.code` spelling.
            pub const fn code(self) -> &'static str {
                match self {
                    $( Self::$name => stringify!($name) ),*
                }
            }

            pub const fn label(self) -> &'static str {
                match self {
                    $( Self::$name => $label ),*
                }
            }

            /// Windows virtual-key code used by the SendInput backend.
            pub fn windows_vk(self) -> Option<u16> {
                match self {
                    $( Self::$name => $vk ),*
                }
            }
        }
    };
}

define_keys! {
    // Letters.
    KeyA => ("A", Some(0x41)), KeyB => ("B", Some(0x42)), KeyC => ("C", Some(0x43)),
    KeyD => ("D", Some(0x44)), KeyE => ("E", Some(0x45)), KeyF => ("F", Some(0x46)),
    KeyG => ("G", Some(0x47)), KeyH => ("H", Some(0x48)), KeyI => ("I", Some(0x49)),
    KeyJ => ("J", Some(0x4A)), KeyK => ("K", Some(0x4B)), KeyL => ("L", Some(0x4C)),
    KeyM => ("M", Some(0x4D)), KeyN => ("N", Some(0x4E)), KeyO => ("O", Some(0x4F)),
    KeyP => ("P", Some(0x50)), KeyQ => ("Q", Some(0x51)), KeyR => ("R", Some(0x52)),
    KeyS => ("S", Some(0x53)), KeyT => ("T", Some(0x54)), KeyU => ("U", Some(0x55)),
    KeyV => ("V", Some(0x56)), KeyW => ("W", Some(0x57)), KeyX => ("X", Some(0x58)),
    KeyY => ("Y", Some(0x59)), KeyZ => ("Z", Some(0x5A)),

    // Digits.
    Digit0 => ("0", Some(0x30)), Digit1 => ("1", Some(0x31)), Digit2 => ("2", Some(0x32)),
    Digit3 => ("3", Some(0x33)), Digit4 => ("4", Some(0x34)), Digit5 => ("5", Some(0x35)),
    Digit6 => ("6", Some(0x36)), Digit7 => ("7", Some(0x37)), Digit8 => ("8", Some(0x38)),
    Digit9 => ("9", Some(0x39)),

    // Function keys.
    F1 => ("F1", Some(0x70)), F2 => ("F2", Some(0x71)), F3 => ("F3", Some(0x72)),
    F4 => ("F4", Some(0x73)), F5 => ("F5", Some(0x74)), F6 => ("F6", Some(0x75)),
    F7 => ("F7", Some(0x76)), F8 => ("F8", Some(0x77)), F9 => ("F9", Some(0x78)),
    F10 => ("F10", Some(0x79)), F11 => ("F11", Some(0x7A)), F12 => ("F12", Some(0x7B)),
    F13 => ("F13", Some(0x7C)), F14 => ("F14", Some(0x7D)), F15 => ("F15", Some(0x7E)),
    F16 => ("F16", Some(0x7F)), F17 => ("F17", Some(0x80)), F18 => ("F18", Some(0x81)),
    F19 => ("F19", Some(0x82)), F20 => ("F20", Some(0x83)), F21 => ("F21", Some(0x84)),
    F22 => ("F22", Some(0x85)), F23 => ("F23", Some(0x86)), F24 => ("F24", Some(0x87)),

    // Punctuation and editing keys.
    Backquote => ("`", Some(0xC0)),
    Minus => ("-", Some(0xBD)),
    Equal => ("=", Some(0xBB)),
    Backspace => ("Backspace", Some(0x08)),
    Tab => ("Tab", Some(0x09)),
    Escape => ("Esc", Some(0x1B)),
    BracketLeft => ("[", Some(0xDB)),
    BracketRight => ("]", Some(0xDD)),
    Backslash => ("\\", Some(0xDC)),
    CapsLock => ("Caps Lock", Some(0x14)),
    Semicolon => (";", Some(0xBA)),
    Quote => ("'", Some(0xDE)),
    Enter => ("Enter", Some(0x0D)),
    Comma => (",", Some(0xBC)),
    Period => (".", Some(0xBE)),
    Slash => ("/", Some(0xBF)),
    Space => ("Space", Some(0x20)),
    IntlBackslash => ("Intl \\", Some(0xE2)),

    // Navigation / lock keys.
    PrintScreen => ("Print Screen", Some(0x2C)),
    ScrollLock => ("Scroll Lock", Some(0x91)),
    Pause => ("Pause", Some(0x13)),
    Insert => ("Insert", Some(0x2D)),
    Home => ("Home", Some(0x24)),
    PageUp => ("Page Up", Some(0x21)),
    Delete => ("Delete", Some(0x2E)),
    End => ("End", Some(0x23)),
    PageDown => ("Page Down", Some(0x22)),
    ArrowRight => ("Right", Some(0x27)),
    ArrowLeft => ("Left", Some(0x25)),
    ArrowDown => ("Down", Some(0x28)),
    ArrowUp => ("Up", Some(0x26)),

    // Numpad. Enter must appear after the main Enter so legacy VK 0x0D maps
    // to the normal Enter key.
    NumLock => ("Num Lock", Some(0x90)),
    NumpadDivide => ("Num /", Some(0x6F)),
    NumpadMultiply => ("Num *", Some(0x6A)),
    NumpadSubtract => ("Num -", Some(0x6D)),
    NumpadAdd => ("Num +", Some(0x6B)),
    NumpadEnter => ("Num Enter", Some(0x0D)),
    NumpadDecimal => ("Num .", Some(0x6E)),
    Numpad0 => ("Num 0", Some(0x60)),
    Numpad1 => ("Num 1", Some(0x61)),
    Numpad2 => ("Num 2", Some(0x62)),
    Numpad3 => ("Num 3", Some(0x63)),
    Numpad4 => ("Num 4", Some(0x64)),
    Numpad5 => ("Num 5", Some(0x65)),
    Numpad6 => ("Num 6", Some(0x66)),
    Numpad7 => ("Num 7", Some(0x67)),
    Numpad8 => ("Num 8", Some(0x68)),
    Numpad9 => ("Num 9", Some(0x69)),

    // Modifiers.
    ShiftLeft => ("Left Shift", Some(0xA0)),
    ShiftRight => ("Right Shift", Some(0xA1)),
    ControlLeft => ("Left Ctrl", Some(0xA2)),
    ControlRight => ("Right Ctrl", Some(0xA3)),
    AltLeft => ("Left Alt", Some(0xA4)),
    AltRight => ("Right Alt", Some(0xA5)),
    MetaLeft => ("Left Meta", Some(0x5B)),
    MetaRight => ("Right Meta", Some(0x5C)),
    ContextMenu => ("Menu", Some(0x5D)),

    // Media / browser / launch keys.
    MediaTrackNext => ("Next Track", Some(0xB0)),
    MediaTrackPrevious => ("Prev Track", Some(0xB1)),
    MediaStop => ("Stop", Some(0xB2)),
    MediaPlayPause => ("Play/Pause", Some(0xB3)),
    AudioVolumeMute => ("Mute", Some(0xAD)),
    AudioVolumeDown => ("Volume Down", Some(0xAE)),
    AudioVolumeUp => ("Volume Up", Some(0xAF)),
    LaunchMail => ("Mail", Some(0xB4)),
    LaunchMediaPlayer => ("Media", Some(0xB5)),
    LaunchApp1 => ("App 1", Some(0xB6)),
    LaunchApp2 => ("App 2", Some(0xB7)),
    BrowserBack => ("Back", Some(0xA6)),
    BrowserForward => ("Forward", Some(0xA7)),
    BrowserRefresh => ("Refresh", Some(0xA8)),
    BrowserStop => ("Stop", Some(0xA9)),
    BrowserSearch => ("Search", Some(0xAA)),
    BrowserFavorites => ("Favorites", Some(0xAB)),
    BrowserHome => ("Home", Some(0xAC)),
}

impl KeyCode {
    /// Windows treats some keys as extended keys even when their scan code
    /// alone is not enough to tell them apart (e.g. numpad Enter).
    pub fn windows_extended(self) -> bool {
        matches!(self, Self::NumpadEnter)
    }

    /// Converts a Windows virtual-key number from the v1 config format.
    ///
    /// Generic modifier VKs (0x10/0x11/0x12) map to the left-hand key, which
    /// is what the old egui key map emitted.
    pub fn from_legacy_vk(vk: u16) -> Option<Self> {
        match vk {
            0x10 => Some(Self::ShiftLeft),
            0x11 => Some(Self::ControlLeft),
            0x12 => Some(Self::AltLeft),
            _ => Self::ALL
                .iter()
                .copied()
                .find(|key| key.windows_vk() == Some(vk)),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KeyOption {
    pub code: String,
    pub label: String,
}

/// All keys the GUI's manual picker should offer.
pub fn catalog() -> Vec<KeyOption> {
    KeyCode::ALL
        .iter()
        .map(|key| KeyOption {
            code: key.code().to_string(),
            label: key.label().to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_unique() {
        let mut codes: Vec<&str> = KeyCode::ALL.iter().map(|k| k.code()).collect();
        codes.sort_unstable();
        let before = codes.len();
        codes.dedup();
        assert_eq!(before, codes.len());
    }

    #[test]
    fn legacy_vks_convert() {
        assert_eq!(KeyCode::from_legacy_vk(0x11), Some(KeyCode::ControlLeft));
        assert_eq!(KeyCode::from_legacy_vk(0x4B), Some(KeyCode::KeyK));
        assert_eq!(KeyCode::from_legacy_vk(0x20), Some(KeyCode::Space));
        assert_eq!(KeyCode::from_legacy_vk(0x0D), Some(KeyCode::Enter));
        assert_eq!(KeyCode::from_legacy_vk(0x1B), Some(KeyCode::Escape));
        assert!(KeyCode::ALL
            .iter()
            .all(|key| key.windows_vk().is_some()));
    }

    #[test]
    fn serde_uses_w3c_spelling() {
        let json = serde_json::to_string(&KeyCode::ControlLeft).unwrap();
        assert_eq!(json, "\"ControlLeft\"");
        let parsed: KeyCode = serde_json::from_str("\"NumpadEnter\"").unwrap();
        assert_eq!(parsed, KeyCode::NumpadEnter);
    }
}
