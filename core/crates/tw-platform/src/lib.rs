//! App directories, settings, logging, keychain and accent colour.

pub mod settings;

use std::path::{Path, PathBuf};

use directories::BaseDirs;

/// The app ID. It is also the name of the app data directory.
///
/// `directories::ProjectDirs` would make it lower case on Linux, so the path is
/// built from the base directory instead.
const APP_ID: &str = "io.github.Yannick013024.TypeWriter";

/// The directory where the app keeps its own data.
///
/// `base` replaces the system's folder for app data, so that tests never touch
/// the real one. Returns `None` when the system has no home directory.
pub fn data_dir(base: Option<&Path>) -> Option<PathBuf> {
    let base = match base {
        Some(base) => base.to_path_buf(),
        None => BaseDirs::new()?.data_dir().to_path_buf(),
    };
    Some(base.join(APP_ID))
}
