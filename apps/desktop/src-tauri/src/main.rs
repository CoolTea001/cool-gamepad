// The whole app is in `lib.rs` so the same code can be tested as a library and
// so a future mobile target can reuse it.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |name: &str| args.iter().any(|arg| arg == name);

    // Diagnostics run headless: they must not start the tray, the input thread
    // or a window, so they are handled before Tauri is built.
    if has("--help") || has("-h") {
        println!("{}", cool_gamepad::help_text());
        return;
    }
    if has("--version") {
        println!("cool-gamepad {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if has("--selftest") {
        print!("{}", cool_gamepad::selftest_report());
        return;
    }

    cool_gamepad::run();
}
