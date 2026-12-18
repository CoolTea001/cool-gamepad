//! The Rune desktop shell: tray identity, menu callbacks, and login item.

use std::sync::{Arc, OnceLock};
use std::time::Instant;

use rune::{AppHandle, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec};

use crate::state::Shared;
use crate::ui::Cool;

static TRAY: OnceLock<Arc<Tray>> = OnceLock::new();

pub fn install_tray(handle: AppHandle<Cool>, shared: Shared) {
    let icon = {
        #[cfg(target_os = "macos")]
        {
            TrayIcon::from_png(include_bytes!("../assets/tray-template.png"))
                .expect("tray icon")
                .template(true)
        }
        #[cfg(not(target_os = "macos"))]
        {
            TrayIcon::from_png(include_bytes!("../assets/tray.png")).expect("tray icon")
        }
    };
    let spec = TraySpec::new("cool-gamepad", "Cool Gamepad", icon)
        .tooltip(tooltip(&shared))
        .menu(menu(&shared));

    let tray = Arc::new_cyclic(|weak| {
        let weak = weak.clone();
        let handle = handle.clone();
        let shared = shared.clone();
        Tray::new(spec, move |event| {
            on_tray_event(event, &handle, &shared, weak.upgrade())
        })
        .expect("could not create the tray icon")
    });
    let _ = TRAY.set(tray);
}

fn on_tray_event(
    event: TrayEvent,
    handle: &AppHandle<Cool>,
    shared: &Shared,
    tray: Option<Arc<Tray>>,
) {
    match event {
        TrayEvent::Activate { .. } => {
            handle.open();
            handle.focus();
        }
        TrayEvent::MenuOpened => {
            refresh(shared, tray.as_deref());
        }
        TrayEvent::Menu(id) => match id.as_str() {
            "open" => {
                handle.open();
                handle.focus();
            }
            "enabled" => {
                shared.with(|state, _| {
                    let enabled = !state.enabled();
                    state.set_enabled(enabled);
                });
                refresh(shared, tray.as_deref());
                handle.update(|_, tx| tx.instant());
            }
            "permission" => {
                shared.with(|state, injector| {
                    if injector.refresh(true) {
                        state.note("INPUT", "input permission granted");
                    }
                });
                refresh(shared, tray.as_deref());
                handle.open();
                handle.update(|_, tx| tx.instant());
            }
            "quit" => {
                shared.with(|state, injector| state.shutdown(injector));
                handle.quit();
            }
            _ => {}
        },
        _ => {}
    }
}

fn refresh(shared: &Shared, tray: Option<&Tray>) {
    if let Some(tray) = tray {
        tray.set_menu(menu(shared));
        tray.set_tooltip(tooltip(shared));
    }
}

fn tooltip(shared: &Shared) -> String {
    let snap = shared.snapshot(Instant::now());
    let device = snap.device.as_deref().unwrap_or("no controller");
    let mapping = if snap.enabled {
        format!("{} mappings", snap.bindings.len())
    } else {
        "paused".to_string()
    };
    format!("Cool Gamepad — {device}, {mapping}")
}

fn menu(shared: &Shared) -> Vec<TrayItem> {
    let snap = shared.snapshot(Instant::now());
    let count = snap.bindings.len();
    let status = match &snap.device {
        Some(device) => format!(
            "{device} · {} {}",
            count,
            if count == 1 { "mapping" } else { "mappings" }
        ),
        None => "No controller connected".to_string(),
    };
    let mut items = vec![
        TrayItem::action("open", "Open Cool Gamepad"),
        TrayItem::Separator,
        TrayItem::check("enabled", "Mapping enabled", snap.enabled),
        TrayItem::action("status", status).enabled(false),
    ];
    if !(snap.inject_available && !snap.inject_blocked) {
        items.push(TrayItem::action("permission", "Input permission needed…"));
    }
    items.push(TrayItem::Separator);
    items.push(TrayItem::action("quit", "Quit"));
    items
}
