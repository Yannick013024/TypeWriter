//! App directories, settings, logging, keychain and accent colour.

use std::path::{Path, PathBuf};

use directories::BaseDirs;

/// The app ID. It is also the name of the app data directory.
///
/// `directories::ProjectDirs` would make it lower case on Linux, so the path is
/// built from the base directory instead.
const APP_ID: &str = "io.github.Yannick013024.TypeWriter";

/// The directory where the app keeps its own data.
///
/// Returns `None` when the system has no home directory.
pub fn data_dir(_base: Option<&Path>) -> Option<PathBuf> {
    Some(BaseDirs::new()?.data_dir().join(APP_ID))
}
