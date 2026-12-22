//! App directories, settings, logging, keychain and accent colour.

use std::path::{Path, PathBuf};

/// The directory where the app keeps its own data.
pub fn data_dir(_base: Option<&Path>) -> Option<PathBuf> {
    None
}
