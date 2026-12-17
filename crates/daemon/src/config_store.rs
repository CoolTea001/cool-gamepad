//! Configuration locations, v2 JSON persistence and v1 migration.

use cool_gamepad_core::legacy;
use cool_gamepad_core::mapping::Config;
use std::fs;
use std::io;
use std::path::PathBuf;

pub struct Loaded {
    pub config: Config,
    /// Path the GUI should show / future saves should try first.
    pub path: PathBuf,
    pub warnings: Vec<String>,
    /// True when a v1 file was imported and should be written back as v2.
    pub needs_save: bool,
    pub error: Option<String>,
}

pub fn config_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("COOL_GAMEPAD_CONFIG_DIR") {
        return Some(PathBuf::from(dir));
    }
    base_config_dir()
}

#[cfg(target_os = "windows")]
fn base_config_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|base| PathBuf::from(base).join("cool-gamepad"))
}

#[cfg(target_os = "macos")]
fn base_config_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| {
        PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("cool-gamepad")
    })
}

#[cfg(all(unix, not(target_os = "macos")))]
fn base_config_dir() -> Option<PathBuf> {
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
        return Some(PathBuf::from(xdg).join("cool-gamepad"));
    }
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config").join("cool-gamepad"))
}

/// Writable locations, most preferred first: the user config directory and
/// the portable location next to the daemon executable.
pub fn candidate_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(dir) = config_dir() {
        dirs.push(dir);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            dirs.push(parent.to_path_buf());
        }
    }
    dirs.dedup();
    dirs
}

fn display_path(path: &PathBuf) -> String {
    path.display().to_string()
}

pub fn load() -> Loaded {
    let dirs = candidate_dirs();
    let primary = dirs
        .first()
        .cloned()
        .unwrap_or_else(|| PathBuf::from("."));
    let default_path = primary.join("mappings.json");

    for dir in &dirs {
        let json_path = dir.join("mappings.json");
        if json_path.exists() {
            let error = match fs::read_to_string(&json_path) {
                Ok(text) => match Config::from_json(&text) {
                    Ok(config) => {
                        return Loaded {
                            config,
                            path: json_path,
                            warnings: Vec::new(),
                            needs_save: false,
                            error: None,
                        }
                    }
                    Err(error) => Some(format!(
                        "Could not parse {}: {error}",
                        display_path(&json_path)
                    )),
                },
                Err(error) => Some(format!(
                    "Could not read {}: {error}",
                    display_path(&json_path)
                )),
            };
            // A present but broken v2 file wins over any legacy file: do not
            // silently fall back to an older snapshot of the configuration.
            return Loaded {
                config: Config::default(),
                path: json_path,
                warnings: Vec::new(),
                needs_save: false,
                error,
            };
        }

        let legacy_path = dir.join("mappings.txt");
        if legacy_path.exists() {
            if let Ok(text) = fs::read_to_string(&legacy_path) {
                let (config, warnings) = legacy::import_v1(&text);
                return Loaded {
                    config,
                    path: default_path,
                    warnings,
                    needs_save: true,
                    error: None,
                };
            }
        }
    }

    Loaded {
        config: Config::default(),
        path: default_path,
        warnings: Vec::new(),
        needs_save: false,
        error: None,
    }
}

/// Writes the v2 JSON to the first writable candidate directory.
pub fn save(config: &Config) -> Result<PathBuf, String> {
    let text = config.to_json();
    let mut last_error = None;

    for dir in candidate_dirs() {
        if let Err(error) = fs::create_dir_all(&dir) {
            last_error = Some(format!("could not create {}: {error}", display_path(&dir)));
            continue;
        }
        let path = dir.join("mappings.json");
        match write_atomic(&path, &text) {
            Ok(()) => return Ok(path),
            Err(error) => {
                last_error = Some(format!("could not write {}: {error}", display_path(&path)));
            }
        }
    }

    Err(last_error.unwrap_or_else(|| "no writable configuration directory".to_string()))
}

fn write_atomic(path: &std::path::Path, text: &str) -> io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, text)?;
    match fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(_) => {
            // Windows can refuse to replace a file that another process holds
            // open; fall back to an in-place write rather than losing the edit.
            let _ = fs::remove_file(&tmp);
            fs::write(path, text)
        }
    }
}
