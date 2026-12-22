//! App directories, settings, logging, keychain and accent colour.

use std::path::Path;

use tw_platform::{data_dir, settings};

/// What the app needs to show its first window.
pub struct AppStart {
    /// The version of the core.
    pub version: String,
    /// Why the settings could not be read or created, if that went wrong.
    pub settings_problem: Option<String>,
}

/// Starts the core: reads the settings, or creates them on first launch.
///
/// `data_base` replaces the system's folder for app data, for tests.
pub fn start_app(data_base: Option<String>) -> AppStart {
    let settings_problem = match data_dir(data_base.as_deref().map(Path::new)) {
        Some(dir) => settings::load(&dir)
            .problem
            .map(|problem| problem.to_string()),
        None => Some("could not find your home directory".to_owned()),
    };
    AppStart {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        settings_problem,
    }
}
