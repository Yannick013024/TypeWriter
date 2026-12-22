//! Tests for `settings.toml` (P1.1).

mod support;

use std::collections::BTreeMap;
use std::fs;

use support::TempDir;
use tw_platform::settings::{self, EditingMode, Language, LogLevel, SeedColor, Settings, Theme};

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

#[test]
fn first_launch_creates_the_file_with_every_default() {
    let dir = TempDir::new();
    let app_data = dir.path().join("not-created-yet");

    settings::load(&app_data);

    let file = fs::read_to_string(app_data.join("settings.toml")).unwrap_or_default();
    assert_eq!(file, DEFAULT_FILE);
}

const CUSTOM_FILE: &str = r##"version = 1
theme = "dark"
seed-color = "#00695C"
language = "nl"
log-level = "debug"
beta-updates = true
git-enabled = true
editing-mode = "visual"
recent-projects = ["/home/me/essay", "/home/me/thesis"]

[shortcuts]
"file.export" = "Ctrl+E"
"##;

fn custom_settings() -> Settings {
    Settings {
        theme: Theme::Dark,
        seed_color: SeedColor::Rgb(0x0000_695C),
        language: Language::Dutch,
        log_level: LogLevel::Debug,
        beta_updates: true,
        git_enabled: true,
        editing_mode: EditingMode::Visual,
        recent_projects: vec!["/home/me/essay".into(), "/home/me/thesis".into()],
        shortcuts: BTreeMap::from([("file.export".into(), "Ctrl+E".into())]),
    }
}

#[test]
fn every_key_is_read() {
    let dir = TempDir::new();
    fs::write(dir.path().join("settings.toml"), CUSTOM_FILE).unwrap();

    assert_eq!(settings::load(dir.path()), custom_settings());
}

#[test]
fn an_invalid_value_falls_back_to_the_default_of_that_key() {
    let cases = [
        "theme = \"purple\"",
        "seed-color = \"teal\"",
        "seed-color = \"#00695\"",
        "seed-color = \"#+0695C\"",
        "language = 3",
        "log-level = \"loud\"",
        "beta-updates = \"yes\"",
        "git-enabled = 1",
        "editing-mode = []",
        "recent-projects = [\"/home/me/essay\", 3]",
        "shortcuts = \"none\"",
        "[shortcuts]\n\"file.export\" = 3",
    ];
    for case in cases {
        let dir = TempDir::new();
        fs::write(dir.path().join("settings.toml"), case).unwrap();

        assert_eq!(settings::load(dir.path()), Settings::default(), "{case}");
    }
}

#[test]
fn every_key_survives_a_round_trip() {
    let dir = TempDir::new();

    settings::update(dir.path(), |settings| *settings = custom_settings());

    assert_eq!(settings::load(dir.path()), custom_settings());
}
