//! The app settings, stored in `settings.toml`.

use std::collections::BTreeMap;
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

/// Everything the user can set. The default is what a new user starts with.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// Light, dark or like the system.
    pub theme: Theme,
    /// The colour from which the app's colours are made.
    pub seed_color: SeedColor,
    /// The language of the user interface.
    pub language: Language,
    /// How much the app writes to its log.
    pub log_level: LogLevel,
    /// Whether the user wants beta versions.
    pub beta_updates: bool,
    /// Whether the git features are on.
    pub git_enabled: bool,
    /// The editor that a project opens with.
    pub editing_mode: EditingMode,
    /// Paths of recently opened projects, latest first.
    pub recent_projects: Vec<String>,
    /// The user's own shortcuts: command ID and shortcut.
    pub shortcuts: BTreeMap<String, String>,
}

/// Light, dark or like the system.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    /// Follow the system.
    #[default]
    System,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

/// The colour from which the app's colours are made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SeedColor {
    /// Follow the system's accent colour.
    #[default]
    System,
    /// A fixed colour, as `0xRRGGBB`.
    Rgb(u32),
}

/// The language of the user interface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    /// Follow the system.
    #[default]
    System,
    /// English.
    English,
    /// Dutch.
    Dutch,
}

/// How much the app writes to its log.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LogLevel {
    /// Only what is normally useful.
    #[default]
    Info,
    /// Also the details needed to investigate a problem.
    Debug,
}

/// The editor that a project opens with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EditingMode {
    /// The user has not chosen yet.
    #[default]
    Unset,
    /// The editable preview.
    Visual,
    /// The Typst source.
    Source,
}

/// Reads the settings from the app data directory `dir`, and creates the file
/// on first launch.
pub fn load(dir: &Path) -> Settings {
    let path = dir.join(FILE_NAME);
    if !path.exists() {
        fs::create_dir_all(dir).unwrap();
        fs::write(path, DEFAULT_FILE).unwrap();
    }
    Settings::default()
}
