//! Tests for the app data directory (P1.1). The expected paths are the ones in
//! `spec/tech-stack.md`; each system checks its own path.

use std::env;
use std::path::{Path, PathBuf};

use tw_platform::data_dir;

#[cfg(target_os = "macos")]
fn expected_base() -> PathBuf {
    PathBuf::from(env::var_os("HOME").unwrap()).join("Library/Application Support")
}

#[cfg(target_os = "linux")]
fn expected_base() -> PathBuf {
    env::var_os("XDG_DATA_HOME").map_or_else(
        || PathBuf::from(env::var_os("HOME").unwrap()).join(".local/share"),
        PathBuf::from,
    )
}

#[test]
fn the_data_directory_keeps_the_capitals_of_the_app_id() {
    let expected = expected_base().join("io.github.Yannick013024.TypeWriter");

    assert_eq!(data_dir(None), Some(expected));
}

#[test]
fn a_test_can_replace_the_base_directory() {
    let expected = PathBuf::from("/elsewhere/io.github.Yannick013024.TypeWriter");

    assert_eq!(data_dir(Some(Path::new("/elsewhere"))), Some(expected));
}
