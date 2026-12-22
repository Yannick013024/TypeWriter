//! Tests for `settings.toml` (P1.1).

mod support;

use std::fs;

use support::TempDir;
use tw_platform::settings;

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
