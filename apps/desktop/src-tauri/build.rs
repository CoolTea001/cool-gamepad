fn main() {
    tauri_build::build();
    // App icons and tray glyphs are embedded at compile time, but Tauri only
    // watches its config by default. Watch the icon directory so regenerated
    // assets are picked up by the next build.
    println!("cargo:rerun-if-changed=icons");
}
