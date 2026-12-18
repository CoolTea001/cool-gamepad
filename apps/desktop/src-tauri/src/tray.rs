//! Tray icon and menu.
//!
//! The menu is rebuilt only when something actually changed (window edit,
//! gesture toggle, controller hotplug), never on a timer: a tray that polls
//! would wake the CPU forever and costs far more battery than the mapping
//! itself.

use std::sync::Arc;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::state::Shared;

const TRAY_ID: &str = "main";

// macOS uses the glyph's alpha as a template image, so the menu bar tints it
// with the system's monochrome foreground color in both light and dark modes.
// Windows/Linux get the compact neutral badge, which stays visible on either
// a light or a dark taskbar without relying on macOS's template support.
#[cfg(target_os = "macos")]
const TRAY_ICON: tauri::image::Image<'static> = tauri::include_image!("./icons/tray-template.png");
#[cfg(not(target_os = "macos"))]
const TRAY_ICON: tauri::image::Image<'static> = tauri::include_image!("./icons/tray.png");

/// Installs the tray icon once, at startup.
pub fn install(app: &AppHandle, shared: &Shared) -> tauri::Result<()> {
    let menu = build_menu(app, shared)?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("Cool Gamepad")
        .menu(&menu)
        // Left click opens the window; the menu is for right click. On Linux
        // libappindicator only ever shows the menu, so the menu also carries
        // an explicit "Open" item.
        .show_menu_on_left_click(false)
        .on_menu_event(on_menu_event)
        .on_tray_icon_event(on_tray_event);

    builder = builder.icon_templated(TRAY_ICON);

    let tray = builder.build(app)?;
    // Hold on to the tray so it is not dropped with the builder.
    app.manage(TrayHandle(Arc::new(tray)));
    Ok(())
}

struct TrayHandle(#[allow(dead_code)] Arc<tauri::tray::TrayIcon<Wry>>);

/// Rebuilds the menu from current state. Cheap, and only called on change.
pub fn refresh(app: &AppHandle, shared: &Shared) {
    if app.tray_by_id(TRAY_ID).is_none() {
        return;
    }
    match build_menu(app, shared) {
        Ok(menu) => {
            if let Some(tray) = app.tray_by_id(TRAY_ID) {
                let _ = tray.set_menu(Some(menu));
                let tooltip = shared.with(|state, injector| {
                    let snapshot = state.snapshot(std::time::Instant::now(), injector);
                    tooltip_for(&snapshot)
                });
                let _ = tray.set_tooltip(Some(&tooltip));
            }
        }
        Err(error) => eprintln!("cool-gamepad: could not rebuild the tray menu: {error}"),
    }
}

fn tooltip_for(snapshot: &crate::state::Snapshot) -> String {
    let device = snapshot.device.as_deref().unwrap_or("no controller");
    let mapping = if snapshot.enabled {
        format!("{} mappings", snapshot.bindings.len())
    } else {
        "paused".to_string()
    };
    format!("Cool Gamepad — {device}, {mapping}")
}

fn build_menu(app: &AppHandle, shared: &Shared) -> tauri::Result<Menu<Wry>> {
    let (enabled, count, device, inject_ok) = shared.with(|state, injector| {
        let snapshot = state.snapshot(std::time::Instant::now(), injector);
        (
            snapshot.enabled,
            snapshot.bindings.len(),
            snapshot.device.clone(),
            snapshot.inject_available && !snapshot.inject_blocked,
        )
    });

    let menu = Menu::new(app)?;
    menu.append(&MenuItem::with_id(
        app,
        "open",
        "Open Cool Gamepad",
        true,
        None::<&str>,
    )?)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&CheckMenuItem::with_id(
        app,
        "enabled",
        "Mapping enabled",
        true,
        enabled,
        None::<&str>,
    )?)?;

    let status = match &device {
        Some(device) => {
            let suffix = if count == 1 {
                "1 mapping".to_string()
            } else {
                format!("{count} mappings")
            };
            format!("{device} · {suffix}")
        }
        None => "No controller connected".to_string(),
    };
    menu.append(&MenuItem::with_id(
        app,
        "status",
        status,
        false,
        None::<&str>,
    )?)?;

    if !inject_ok {
        menu.append(&MenuItem::with_id(
            app,
            "permission",
            "Input permission needed…",
            true,
            None::<&str>,
        )?)?;
    }

    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?)?;
    Ok(menu)
}

fn on_menu_event(app: &AppHandle, event: tauri::menu::MenuEvent) {
    let Some(state) = app.try_state::<crate::App>() else {
        return;
    };
    let shared = state.shared().clone();

    match event.id().as_ref() {
        "open" => crate::open_window(app),
        "enabled" => {
            let on = shared.with(|state, _| !state.enabled());
            let reply = shared.with(|state, injector| {
                state.set_enabled(on);
                state.snapshot(std::time::Instant::now(), injector)
            });
            let _ = reply;
            refresh(app, &shared);
        }
        "permission" => {
            // Ask the OS to (re)prompt, then rebuild so the item disappears.
            shared.with(|state, injector| {
                let granted = injector.refresh(true);
                if granted {
                    state.note("INPUT", "input permission granted");
                }
            });
            refresh(app, &shared);
            crate::open_window(app);
        }
        "quit" => {
            state.stop.store(true, std::sync::atomic::Ordering::SeqCst);
            app.exit(0);
        }
        _ => {}
    }
}

fn on_tray_event(tray: &tauri::tray::TrayIcon, event: TrayIconEvent) {
    // Only a left *release* opens the window, so the click that dismisses a
    // menu does not immediately reopen it.
    if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
    } = event
    {
        crate::open_window(tray.app_handle());
    }
}
