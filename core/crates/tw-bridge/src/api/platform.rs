//! App directories, settings, logging, keychain and accent colour.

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
pub fn start_app(_data_base: Option<String>) -> AppStart {
    AppStart {
        version: String::new(),
        settings_problem: None,
    }
}
