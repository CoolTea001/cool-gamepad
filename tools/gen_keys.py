#!/usr/bin/env python3
"""Generate `crates/core/src/keys.rs`.

One physical key identity per key, plus the native code each desktop OS wants
when injecting it:

* Windows -> virtual-key code (SendInput converts it to a scan code)
* macOS   -> `CGKeyCode` from HIToolbox `Events.h` (`kVK_*`)
* Linux   -> X11 keysym (`XK_*` / `XF86XK_*`)

Keeping all three in one table is the only way to stop them drifting apart:
adding a key means adding one row here, then rerunning this script.
"""

from __future__ import annotations

from pathlib import Path
from typing import Optional

ROOT = Path(__file__).resolve().parent.parent
TARGET = ROOT / "crates" / "core" / "src" / "keys.rs"

# A row is (variant, label, windows_vk, macos_keycode, x11_keysym).
# `None` means the key does not exist on that platform.
Row = tuple[str, str, Optional[int], Optional[int], Optional[int]]

# --- letters ---------------------------------------------------------------
# macOS follows the physical ANSI positions, so this is not alphabetical.
MAC_LETTERS = {
    "A": 0x00, "S": 0x01, "D": 0x02, "F": 0x03, "H": 0x04, "G": 0x05,
    "Z": 0x06, "X": 0x07, "C": 0x08, "V": 0x09, "B": 0x0B, "Q": 0x0C,
    "W": 0x0D, "E": 0x0E, "R": 0x0F, "Y": 0x10, "T": 0x11, "O": 0x1F,
    "U": 0x20, "I": 0x22, "P": 0x23, "L": 0x25, "J": 0x26, "K": 0x28,
    "N": 0x2D, "M": 0x2E,
}
LETTERS: list[Row] = [
    (f"Key{letter}", letter, 0x41 + index, MAC_LETTERS[letter], ord(letter.lower()))
    for index, letter in enumerate("ABCDEFGHIJKLMNOPQRSTUVWXYZ")
]

# --- number row ------------------------------------------------------------
MAC_DIGITS = {
    "0": 0x1D, "1": 0x12, "2": 0x13, "3": 0x14, "4": 0x15,
    "5": 0x17, "6": 0x16, "7": 0x1A, "8": 0x1C, "9": 0x19,
}
DIGITS: list[Row] = [
    (f"Digit{digit}", digit, 0x30 + int(digit), MAC_DIGITS[digit], ord(digit))
    for digit in "0123456789"
]

# --- function keys ---------------------------------------------------------
# macOS stops at F20; F21-F24 exist only on Windows and X11.
MAC_FKEYS = {
    1: 0x7A, 2: 0x78, 3: 0x63, 4: 0x76, 5: 0x60, 6: 0x61, 7: 0x62,
    8: 0x64, 9: 0x65, 10: 0x6D, 11: 0x67, 12: 0x6F, 13: 0x69, 14: 0x6B,
    15: 0x71, 16: 0x6A, 17: 0x40, 18: 0x4F, 19: 0x50, 20: 0x5A,
}
FKEYS: list[Row] = [
    (f"F{n}", f"F{n}", 0x70 + n - 1, MAC_FKEYS.get(n), 0xFFBE + n - 1)
    for n in range(1, 25)
]

# --- punctuation and editing keys -----------------------------------------
PUNCTUATION: list[Row] = [
    ("Backquote", "`", 0xC0, 0x32, 0x60),
    ("Minus", "-", 0xBD, 0x1B, 0x2D),
    ("Equal", "=", 0xBB, 0x18, 0x3D),
    ("Backspace", "Backspace", 0x08, 0x33, 0xFF08),
    ("Tab", "Tab", 0x09, 0x30, 0xFF09),
    ("Escape", "Esc", 0x1B, 0x35, 0xFF1B),
    ("BracketLeft", "[", 0xDB, 0x21, 0x5B),
    ("BracketRight", "]", 0xDD, 0x1E, 0x5D),
    # Rendered through `rust_label`, so this is the *displayed* character.
    ("Backslash", "\\", 0xDC, 0x2A, 0x5C),
    ("CapsLock", "Caps Lock", 0x14, 0x39, 0xFFE5),
    ("Semicolon", ";", 0xBA, 0x29, 0x3B),
    ("Quote", "'", 0xDE, 0x27, 0x27),
    ("Enter", "Enter", 0x0D, 0x24, 0xFF0D),
    ("Comma", ",", 0xBC, 0x2B, 0x2C),
    ("Period", ".", 0xBE, 0x2F, 0x2E),
    ("Slash", "/", 0xBF, 0x2C, 0x2F),
    ("Space", "Space", 0x20, 0x31, 0x20),
    # ISO 102nd key. Its X11 keysym depends on the layout, so injection skips it.
    ("IntlBackslash", "Intl \\", 0xE2, 0x0A, None),
]

# --- navigation and lock keys ---------------------------------------------
NAVIGATION: list[Row] = [
    # PrintScreen / ScrollLock / Pause have no dedicated Mac key.
    ("PrintScreen", "Print Screen", 0x2C, None, 0xFF61),
    ("ScrollLock", "Scroll Lock", 0x91, None, 0xFF14),
    ("Pause", "Pause", 0x13, None, 0xFF13),
    # Apple maps its Help key onto PC Insert.
    ("Insert", "Insert", 0x2D, 0x72, 0xFF63),
    ("Home", "Home", 0x24, 0x73, 0xFF50),
    ("PageUp", "Page Up", 0x21, 0x74, 0xFF55),
    ("Delete", "Delete", 0x2E, 0x75, 0xFFFF),
    ("End", "End", 0x23, 0x77, 0xFF57),
    ("PageDown", "Page Down", 0x22, 0x79, 0xFF56),
    ("ArrowRight", "Right", 0x27, 0x7C, 0xFF53),
    ("ArrowLeft", "Left", 0x25, 0x7B, 0xFF51),
    ("ArrowDown", "Down", 0x28, 0x7D, 0xFF54),
    ("ArrowUp", "Up", 0x26, 0x7E, 0xFF52),
]

# --- numpad ----------------------------------------------------------------
# Must stay after the main Enter and number row: numpad Enter and Enter share
# Windows VK 0x0D, and the v1 importer picks the first match in table order.
MAC_NUMPAD = {
    0: 0x52, 1: 0x53, 2: 0x54, 3: 0x55, 4: 0x56,
    5: 0x57, 6: 0x58, 7: 0x59, 8: 0x5B, 9: 0x5C,
}
NUMPAD: list[Row] = [
    ("NumLock", "Num Lock", 0x90, None, 0xFF7F),
    ("NumpadDivide", "Num /", 0x6F, 0x4B, 0xFFAF),
    ("NumpadMultiply", "Num *", 0x6A, 0x43, 0xFFAA),
    ("NumpadSubtract", "Num -", 0x6D, 0x4E, 0xFFAD),
    ("NumpadAdd", "Num +", 0x6B, 0x45, 0xFFAB),
    ("NumpadEnter", "Num Enter", 0x0D, 0x4C, 0xFF8D),
    ("NumpadDecimal", "Num .", 0x6E, 0x41, 0xFFAE),
] + [
    (f"Numpad{n}", f"Num {n}", 0x60 + n, MAC_NUMPAD[n], 0xFFB0 + n)
    for n in range(10)
]

# --- modifiers -------------------------------------------------------------
MODIFIERS: list[Row] = [
    ("ShiftLeft", "Left Shift", 0xA0, 0x38, 0xFFE1),
    ("ShiftRight", "Right Shift", 0xA1, 0x3C, 0xFFE2),
    ("ControlLeft", "Left Ctrl", 0xA2, 0x3B, 0xFFE3),
    ("ControlRight", "Right Ctrl", 0xA3, 0x3E, 0xFFE4),
    ("AltLeft", "Left Alt", 0xA4, 0x3A, 0xFFE9),
    ("AltRight", "Right Alt", 0xA5, 0x3D, 0xFFEA),
    # Apple Command sits where Windows has its Meta key.
    ("MetaLeft", "Left Meta", 0x5B, 0x37, 0xFFEB),
    ("MetaRight", "Right Meta", 0x5C, 0x36, 0xFFEC),
    ("ContextMenu", "Menu", 0x5D, None, 0xFF67),
]

# --- media and browser keys ------------------------------------------------
MEDIA: list[Row] = [
    ("MediaTrackNext", "Next Track", 0xB0, None, 0x1008FF17),
    ("MediaTrackPrevious", "Prev Track", 0xB1, None, 0x1008FF16),
    ("MediaStop", "Stop", 0xB2, None, 0x1008FF15),
    ("MediaPlayPause", "Play/Pause", 0xB3, None, 0x1008FF14),
    ("AudioVolumeMute", "Mute", 0xAD, 0x4A, 0x1008FF12),
    ("AudioVolumeDown", "Volume Down", 0xAE, 0x49, 0x1008FF11),
    ("AudioVolumeUp", "Volume Up", 0xAF, 0x48, 0x1008FF13),
    ("LaunchMail", "Mail", 0xB4, None, 0x1008FF19),
    ("LaunchMediaPlayer", "Media", 0xB5, None, 0x1008FF32),
    ("LaunchApp1", "App 1", 0xB6, None, None),
    ("LaunchApp2", "App 2", 0xB7, None, None),
    ("BrowserBack", "Back", 0xA6, None, 0x1008FF26),
    ("BrowserForward", "Forward", 0xA7, None, 0x1008FF27),
    ("BrowserRefresh", "Refresh", 0xA8, None, 0x1008FF29),
    ("BrowserStop", "Stop", 0xA9, None, 0x1008FF28),
    ("BrowserSearch", "Search", 0xAA, None, 0x1008FF1B),
    ("BrowserFavorites", "Favorites", 0xAB, None, 0x1008FF30),
    ("BrowserHome", "Home", 0xAC, None, 0x1008FF18),
]

GROUPS: list[list[Row]] = [
    LETTERS, DIGITS, FKEYS, PUNCTUATION, NAVIGATION, NUMPAD, MODIFIERS, MEDIA,
]
ROWS: list[Row] = [row for group in GROUPS for row in group]

# All accessors are generated inside one macro invocation so a row is the only
# place a platform code is ever written.
MACRO = '''//! Platform-neutral physical key identities.
//!
//! The canonical spelling is the W3C `KeyboardEvent.code` value
//! (`KeyA`, `Digit1`, `ControlLeft`, `F1`, ...). The GUI captures these values
//! from its own keyboard events, and each platform backend translates them to
//! the code its OS injects: a Windows virtual key, a macOS `CGKeyCode`, or an
//! X11 keysym.
//!
//! Generated by `tools/gen_keys.py`. Add a key there and rerun the script
//! instead of editing the table below by hand.

use serde::{Deserialize, Serialize};

macro_rules! define_keys {
    ($( $name:ident => ($label:literal, $vk:expr, $macos:expr, $x11:expr) ),* $(,)?) => {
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

            /// Windows virtual-key code. Available on every host because the
            /// v1 config importer reads Windows codes even on macOS and Linux.
            pub const fn windows_vk(self) -> Option<u16> {
                match self {
                    $( Self::$name => $vk ),*
                }
            }

            /// macOS `CGKeyCode` (`kVK_*`).
            pub const fn macos_keycode(self) -> Option<u16> {
                match self {
                    $( Self::$name => $macos ),*
                }
            }

            /// X11 keysym (`XK_*` / `XF86XK_*`).
            pub const fn x11_keysym(self) -> Option<u32> {
                match self {
                    $( Self::$name => $x11 ),*
                }
            }
        }
    };
}

define_keys! {
'''

ACCESSORS = '''}

impl KeyCode {
    /// The code this platform injects, or `None` when the key does not exist
    /// here. Bindings are validated against this so the UI rejects a key the
    /// OS cannot honour instead of silently dropping it at runtime.
    pub fn native(self) -> Option<u32> {
        #[cfg(target_os = "windows")]
        {
            self.windows_vk().map(u32::from)
        }
        #[cfg(target_os = "macos")]
        {
            self.macos_keycode().map(u32::from)
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            self.x11_keysym()
        }
    }

    /// Windows treats some keys as extended keys even when their scan code
    /// alone is not enough to tell them apart (e.g. numpad Enter).
    #[cfg(target_os = "windows")]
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

/// Every key this platform can inject, for the GUI's manual picker.
pub fn catalog() -> Vec<KeyOption> {
    KeyCode::ALL
        .iter()
        .filter(|key| key.native().is_some())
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
        // Numpad Enter and Enter share VK 0x0D; table order decides the winner.
        assert_eq!(KeyCode::from_legacy_vk(0x0D), Some(KeyCode::Enter));
        assert_eq!(KeyCode::from_legacy_vk(0x1B), Some(KeyCode::Escape));
    }

    #[test]
    fn every_key_has_a_windows_code() {
        assert!(KeyCode::ALL
            .iter()
            .all(|key| key.windows_vk().is_some()));
    }

    #[test]
    fn catalog_matches_what_this_platform_can_inject() {
        let catalog = catalog();
        assert!(!catalog.is_empty());
        for option in &catalog {
            let key = KeyCode::ALL
                .iter()
                .copied()
                .find(|key| key.code() == option.code)
                .expect("catalog entries come from KeyCode::ALL");
            assert!(
                key.native().is_some(),
                "{} is listed but this platform cannot inject it",
                option.code
            );
        }
    }

    #[test]
    fn serde_uses_w3c_spelling() {
        let json = serde_json::to_string(&KeyCode::ControlLeft).unwrap();
        assert_eq!(json, "\\"ControlLeft\\"");
        let parsed: KeyCode = serde_json::from_str("\\"NumpadEnter\\"").unwrap();
        assert_eq!(parsed, KeyCode::NumpadEnter);
    }
}
'''


def rust_label(label: str) -> str:
    """Escapes a label for a Rust string literal."""
    return label.replace("\\", "\\\\").replace('"', '\\"')


def format_value(value: Optional[int]) -> str:
    if value is None:
        return "None"
    # Keysyms are 24-bit; VKs and CGKeyCodes are byte-sized.
    return f"Some(0x{value:04X})"


def render_table() -> str:
    # Two rows per line: scannable, and a change to one key does not rewrite
    # the whole file in a diff.
    lines = []
    for index in range(0, len(ROWS), 2):
        parts = [
            f'{name} => ("{rust_label(label)}", {format_value(vk)}, {format_value(mac)}, {format_value(x11)})'
            for name, label, vk, mac, x11 in ROWS[index : index + 2]
        ]
        lines.append("    " + ", ".join(parts) + ",")
    return "\n".join(lines)


def main() -> None:
    TARGET.write_text(MACRO + render_table() + "\n" + ACCESSORS)
    print(f"wrote {TARGET.relative_to(ROOT)} ({len(ROWS)} keys)")


if __name__ == "__main__":
    main()
