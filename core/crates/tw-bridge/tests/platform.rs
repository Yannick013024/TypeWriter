//! Tests for the platform functions of the bridge (P1.1).

use std::{env, fs, process};

use tw_bridge::api::platform::start_app;

#[test]
fn starting_the_app_gives_its_version() {
    let base = env::temp_dir().join(format!("tw-bridge-version-{}", process::id()));

    let start = start_app(Some(base.display().to_string()));

    let _ = fs::remove_dir_all(&base);
    assert_eq!(start.version, "0.1.0");
}

#[test]
fn starting_the_app_creates_the_settings_file() {
    let base = env::temp_dir().join(format!("tw-bridge-settings-{}", process::id()));

    let start = start_app(Some(base.display().to_string()));

    let file = base.join("io.github.Yannick013024.TypeWriter/settings.toml");
    let created = file.is_file();
    let _ = fs::remove_dir_all(&base);
    assert!(created, "{} was not created", file.display());
    assert_eq!(start.settings_problem, None);
}

#[test]
fn a_problem_with_the_settings_is_reported() {
    // A file where the directory should be
    let base = env::temp_dir().join(format!("tw-bridge-problem-{}", process::id()));
    fs::write(&base, "").unwrap();

    let start = start_app(Some(base.display().to_string()));

    fs::remove_file(&base).unwrap();
    let problem = start.settings_problem.expect("a problem");
    assert!(problem.contains("settings.toml"), "{problem}");
}
