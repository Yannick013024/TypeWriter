//! The app settings, stored in `settings.toml`.

use std::fs;
use std::path::Path;

const FILE_NAME: &str = "settings.toml";

const DEFAULT_FILE: &str = r#"version = 1
theme = "system"
seed-color = "system"
language = "system"
log-level = "info"
beta-updates = false
git-enabled = false
editing-mode = "unset"
recent-projects = []

[shortcuts]
"#;

/// Reads the settings from the app data directory `dir`, and creates the file
/// on first launch.
pub fn load(dir: &Path) {
    let path = dir.join(FILE_NAME);
    if !path.exists() {
        fs::create_dir_all(dir).unwrap();
        fs::write(path, DEFAULT_FILE).unwrap();
    }
}
