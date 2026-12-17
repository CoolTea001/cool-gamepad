//! Import of the v1 `mappings.txt` format.
//!
//! v1 stored Windows virtual-key numbers in `keys:` targets. Import converts
//! each one to the canonical W3C key code; keys that have no modern equivalent
//! are skipped with a warning instead of failing the whole file.

use crate::keys::KeyCode;
use crate::mapping::{Config, MouseButton, Source, Target};

pub fn import_v1(text: &str) -> (Config, Vec<String>) {
    let text = text.trim_start_matches('\u{feff}');
    let mut config = Config::default();
    let mut warnings = Vec::new();

    for (line_no, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        match key {
            "enabled" => {
                config.enabled = value != "0" && !value.eq_ignore_ascii_case("false");
            }
            "toggle" => match parse_source(value) {
                Some(Source::Buttons { mask }) => config.toggle_combo = Some(mask),
                _ => warnings.push(format!(
                    "line {}: unsupported toggle value '{}'",
                    line_no + 1,
                    value
                )),
            },
            "binding" => {
                let Some((src, dst)) = value.split_once(';') else {
                    warnings.push(format!(
                        "line {}: malformed binding '{}'",
                        line_no + 1,
                        value
                    ));
                    continue;
                };
                let Some(source) = parse_source(src) else {
                    warnings.push(format!(
                        "line {}: unsupported source '{}'",
                        line_no + 1,
                        src.trim()
                    ));
                    continue;
                };
                let Some(target) = parse_target(dst, line_no + 1, &mut warnings) else {
                    continue;
                };
                config.set_binding(source, target);
            }
            _ => {}
        }
    }

    (config, warnings)
}

fn parse_source(text: &str) -> Option<Source> {
    let text = text.trim();
    if let Some(hex) = text.strip_prefix("buttons:") {
        let mask = u16::from_str_radix(hex.trim().trim_start_matches("0x"), 16).ok()?;
        if mask == 0 {
            None
        } else {
            Some(Source::Buttons { mask })
        }
    } else if text == "right_stick" || text == "rightstick" {
        Some(Source::RightStick)
    } else if text == "lt" || text == "left_trigger" {
        Some(Source::Lt)
    } else if text == "rt" || text == "right_trigger" {
        Some(Source::Rt)
    } else {
        None
    }
}

fn parse_target(text: &str, line: usize, warnings: &mut Vec<String>) -> Option<Target> {
    let text = text.trim();
    if let Some(rest) = text.strip_prefix("keys:") {
        let mut keys: Vec<KeyCode> = Vec::new();
        for part in rest.split(',') {
            let part = part.trim().trim_start_matches("0x");
            let Ok(vk) = u16::from_str_radix(part, 16) else {
                warnings.push(format!("line {line}: invalid key value '{part}'"));
                continue;
            };
            if vk == 0 || vk > 0xFF {
                warnings.push(format!("line {line}: key VK{vk:02X} out of range"));
                continue;
            }
            match KeyCode::from_legacy_vk(vk) {
                Some(key) => {
                    if !keys.contains(&key) && keys.len() < 8 {
                        keys.push(key);
                    }
                }
                None => warnings.push(format!(
                    "line {line}: key VK{vk:02X} has no cross-platform equivalent, skipped"
                )),
            }
        }
        if keys.is_empty() {
            None
        } else {
            Some(Target::Keys { keys })
        }
    } else if text == "mouse_move" {
        Some(Target::MouseMove)
    } else if text == "wheel_up" {
        Some(Target::WheelUp)
    } else if text == "wheel_down" {
        Some(Target::WheelDown)
    } else if let Some(rest) = text.strip_prefix("mouse:") {
        match rest.trim() {
            "1" => Some(Target::Mouse {
                button: MouseButton::Left,
            }),
            "2" => Some(Target::Mouse {
                button: MouseButton::Right,
            }),
            "3" => Some(Target::Mouse {
                button: MouseButton::Middle,
            }),
            _ => {
                warnings.push(format!("line {line}: unknown mouse button '{rest}'"));
                None
            }
        }
    } else {
        warnings.push(format!("line {line}: unsupported target '{text}'"));
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{BTN_A, BTN_BACK, BTN_RIGHT_SHOULDER, BTN_START};

    #[test]
    fn imports_controller_and_keyboard_bindings() {
        let text = "enabled=1\n\
                    toggle=buttons:0030\n\
                    binding=buttons:1000;keys:20\n\
                    binding=buttons:0200;keys:11,4B\n\
                    binding=right_stick;mouse_move\n\
                    binding=lt;wheel_down\n\
                    binding=rt;wheel_up\n";
        let (config, warnings) = import_v1(text);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert!(config.enabled);
        assert_eq!(config.toggle_combo, Some(BTN_START | BTN_BACK));
        assert_eq!(config.bindings.len(), 5);
        assert_eq!(
            config.bindings[0],
            crate::mapping::Binding {
                source: Source::Buttons { mask: BTN_A },
                target: Target::Keys {
                    keys: vec![KeyCode::Space]
                }
            }
        );
        assert_eq!(
            config.bindings[1],
            crate::mapping::Binding {
                source: Source::Buttons {
                    mask: BTN_RIGHT_SHOULDER
                },
                target: Target::Keys {
                    keys: vec![KeyCode::ControlLeft, KeyCode::KeyK]
                }
            }
        );
    }

    #[test]
    fn disabled_flag_is_kept() {
        let (config, _) = import_v1("enabled=0\n");
        assert!(!config.enabled);
    }
}
