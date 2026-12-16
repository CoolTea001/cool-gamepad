//! Windows backend: SendInput injection and HKCU Run autostart.
//!
//! Hand-written FFI keeps the daemon free of heavy Windows wrapper crates.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use cool_gamepad_core::keys::KeyCode;
use cool_gamepad_core::mapping::{MouseButton, Output};
use std::ffi::c_void;
use std::io;
use std::mem::size_of;

type HWND = isize;
type HKEY = isize;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct MOUSEINPUT {
    dx: i32,
    dy: i32,
    mouseData: u32,
    dwFlags: u32,
    time: u32,
    dwExtraInfo: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct KEYBDINPUT {
    wVk: u16,
    wScan: u16,
    dwFlags: u32,
    time: u32,
    dwExtraInfo: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
union INPUT_UNION {
    mi: MOUSEINPUT,
    ki: KEYBDINPUT,
}

/// INPUT is 40 bytes on x64: a DWORD type plus a 32-byte union aligned to 8.
#[repr(C)]
#[derive(Clone, Copy)]
struct INPUT {
    r#type: u32,
    u: INPUT_UNION,
}

#[cfg(target_pointer_width = "64")]
const _: () = assert!(size_of::<INPUT>() == 40);

const INPUT_MOUSE: u32 = 0;
const INPUT_KEYBOARD: u32 = 1;

const KEYEVENTF_EXTENDEDKEY: u32 = 0x0001;
const KEYEVENTF_KEYUP: u32 = 0x0002;
const KEYEVENTF_SCANCODE: u32 = 0x0008;
const MAPVK_VK_TO_VSC_EX: u32 = 4;

const MOUSEEVENTF_MOVE: u32 = 0x0001;
const MOUSEEVENTF_LEFTDOWN: u32 = 0x0002;
const MOUSEEVENTF_LEFTUP: u32 = 0x0004;
const MOUSEEVENTF_RIGHTDOWN: u32 = 0x0008;
const MOUSEEVENTF_RIGHTUP: u32 = 0x0010;
const MOUSEEVENTF_MIDDLEDOWN: u32 = 0x0020;
const MOUSEEVENTF_MIDDLEUP: u32 = 0x0040;
const MOUSEEVENTF_WHEEL: u32 = 0x0800;

const HKEY_CURRENT_USER: HKEY = 0x8000_0001u32 as isize;
const KEY_SET_VALUE: u32 = 0x0002;
const REG_SZ: u32 = 1;
const RRF_RT_REG_SZ: u32 = 2;

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const AUTOSTART_VALUE: &str = "CoolGamepadDaemon";
/// The v0.4 single-process app registered itself under this name. Remove it
/// when the new daemon autostart is installed so the old egui app does not
/// keep starting a second mapping implementation.
const LEGACY_AUTOSTART_VALUE: &str = "CoolGamepad";

#[link(name = "user32")]
extern "system" {
    fn SendInput(cInputs: u32, pInputs: *const INPUT, cbSize: i32) -> u32;
    fn MapVirtualKeyW(uCode: u32, uMapType: u32) -> u32;
    fn MessageBoxW(hWnd: HWND, lpText: *const u16, lpCaption: *const u16, uType: u32) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    fn RegCreateKeyExW(
        hKey: HKEY,
        lpSubKey: *const u16,
        Reserved: u32,
        lpClass: *const u16,
        dwOptions: u32,
        samDesired: u32,
        lpSecurityAttributes: *const c_void,
        phkResult: *mut HKEY,
        lpdwDisposition: *mut u32,
    ) -> i32;
    fn RegSetValueExW(
        hKey: HKEY,
        lpValueName: *const u16,
        Reserved: u32,
        dwType: u32,
        lpData: *const u8,
        cbData: u32,
    ) -> i32;
    fn RegDeleteValueW(hKey: HKEY, lpValueName: *const u16) -> i32;
    fn RegCloseKey(hKey: HKEY) -> i32;
    fn RegGetValueW(
        hkey: HKEY,
        lpSubKey: *const u16,
        lpValue: *const u16,
        dwFlags: u32,
        pdwType: *mut u32,
        pvData: *mut c_void,
        pcbData: *mut u32,
    ) -> i32;
}

#[link(name = "winmm")]
extern "system" {
    fn timeBeginPeriod(uPeriod: u32) -> u32;
    fn timeEndPeriod(uPeriod: u32) -> u32;
}

pub fn injection_available() -> bool {
    true
}

pub fn is_key_supported(key: KeyCode) -> bool {
    key.windows_vk().is_some()
}

pub fn begin_high_res_timer() {
    unsafe {
        timeBeginPeriod(1);
    }
}

pub fn end_high_res_timer() {
    unsafe {
        timeEndPeriod(1);
    }
}

/// Injects the batch. Returns false when Windows refused any of the events
/// (typically UIPI: a game running elevated while we are not).
pub fn inject(outputs: &[Output]) -> bool {
    if outputs.is_empty() {
        return true;
    }
    let mut inputs = Vec::with_capacity(outputs.len());
    for output in outputs {
        let Some(input) = build(output) else {
            return false;
        };
        inputs.push(input);
    }
    let sent = unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            size_of::<INPUT>() as i32,
        )
    };
    sent == inputs.len() as u32
}

fn build(output: &Output) -> Option<INPUT> {
    Some(match *output {
        Output::Key { key, down } => INPUT {
            r#type: INPUT_KEYBOARD,
            u: INPUT_UNION {
                ki: key_event(key, down)?,
            },
        },
        Output::MouseButton { button, down } => INPUT {
            r#type: INPUT_MOUSE,
            u: INPUT_UNION {
                mi: MOUSEINPUT {
                    dwFlags: mouse_flag(button, down),
                    ..Default::default()
                },
            },
        },
        Output::MouseMove { dx, dy } => INPUT {
            r#type: INPUT_MOUSE,
            u: INPUT_UNION {
                mi: MOUSEINPUT {
                    dx,
                    dy,
                    dwFlags: MOUSEEVENTF_MOVE,
                    ..Default::default()
                },
            },
        },
        Output::Wheel { delta } => INPUT {
            r#type: INPUT_MOUSE,
            u: INPUT_UNION {
                mi: MOUSEINPUT {
                    mouseData: delta as u32,
                    dwFlags: MOUSEEVENTF_WHEEL,
                    ..Default::default()
                },
            },
        },
    })
}

fn mouse_flag(button: MouseButton, down: bool) -> u32 {
    match (button, down) {
        (MouseButton::Left, true) => MOUSEEVENTF_LEFTDOWN,
        (MouseButton::Left, false) => MOUSEEVENTF_LEFTUP,
        (MouseButton::Right, true) => MOUSEEVENTF_RIGHTDOWN,
        (MouseButton::Right, false) => MOUSEEVENTF_RIGHTUP,
        (MouseButton::Middle, true) => MOUSEEVENTF_MIDDLEDOWN,
        (MouseButton::Middle, false) => MOUSEEVENTF_MIDDLEUP,
    }
}

/// Games mostly read scan codes, so inject those; Windows still synthesizes
/// the virtual-key messages desktop apps expect. Keys without a scan code
/// fall back to virtual-key injection.
fn key_event(key: KeyCode, down: bool) -> Option<KEYBDINPUT> {
    let vk = key.windows_vk()?;
    let mapped = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC_EX) };
    let scan = (mapped & 0xFF) as u16;

    if scan == 0 {
        let mut flags = 0;
        if !down {
            flags |= KEYEVENTF_KEYUP;
        }
        return Some(KEYBDINPUT {
            wVk: vk,
            wScan: 0,
            dwFlags: flags,
            time: 0,
            dwExtraInfo: 0,
        });
    }

    let mut flags = KEYEVENTF_SCANCODE;
    if (mapped >> 8) == 0xE0 || key.windows_extended() {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    if !down {
        flags |= KEYEVENTF_KEYUP;
    }
    Some(KEYBDINPUT {
        wVk: 0,
        wScan: scan,
        dwFlags: flags,
        time: 0,
        dwExtraInfo: 0,
    })
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn is_autostart_enabled() -> bool {
    let key = wide(RUN_KEY);
    let value = wide(AUTOSTART_VALUE);
    let mut buf = [0u16; 1024];
    let mut size = (buf.len() * size_of::<u16>()) as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr() as *mut c_void,
            &mut size,
        )
    };
    rc == 0
}

fn delete_value(hkey: HKEY, name: &str) {
    let name = wide(name);
    let _ = unsafe { RegDeleteValueW(hkey, name.as_ptr()) };
}

pub fn set_autostart(enabled: bool) -> io::Result<()> {
    let key = wide(RUN_KEY);
    let mut hkey: HKEY = 0;
    let rc = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            0,
            std::ptr::null(),
            0,
            KEY_SET_VALUE,
            std::ptr::null(),
            &mut hkey,
            std::ptr::null_mut(),
        )
    };
    if rc != 0 {
        return Err(io::Error::from_raw_os_error(rc));
    }

    let result = if enabled {
        let value = wide(AUTOSTART_VALUE);
        let exe = std::env::current_exe()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let command = format!("\"{exe}\"");
        let data: Vec<u16> = command.encode_utf16().chain(std::iter::once(0)).collect();
        let rc = unsafe {
            RegSetValueExW(
                hkey,
                value.as_ptr(),
                0,
                REG_SZ,
                data.as_ptr() as *const u8,
                (data.len() * size_of::<u16>()) as u32,
            )
        };
        if rc == 0 {
            // Migrate from the old single-process app's autostart entry.
            delete_value(hkey, LEGACY_AUTOSTART_VALUE);
            Ok(())
        } else {
            Err(io::Error::from_raw_os_error(rc))
        }
    } else {
        delete_value(hkey, AUTOSTART_VALUE);
        delete_value(hkey, LEGACY_AUTOSTART_VALUE);
        Ok(())
    };

    unsafe {
        RegCloseKey(hkey);
    }
    result
}

/// Simple error dialog for CLI use. The GUI reports errors through IPC.
#[allow(dead_code)]
pub fn notify_error(title: &str, text: &str) {
    let text = wide(text);
    let title = wide(title);
    unsafe {
        MessageBoxW(0, text.as_ptr(), title.as_ptr(), 0x10);
    }
}
