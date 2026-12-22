//! The app settings, stored in `settings.toml`.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::iter;
use std::path::{Path, PathBuf};

use toml_edit::{Array, DocumentMut, Item, Table, TableLike, Value};

const FILE_NAME: &str = "settings.toml";
const INVALID_FILE_NAME: &str = "settings.toml.invalid";

const TEMPORARY_FILE_NAME: &str = "settings.toml.tmp";

/// The version of the file format that this app writes.
const VERSION: i64 = 1;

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

/// The result of [`load`]. The app can always start with these settings.
#[derive(Debug)]
pub struct Loaded {
    /// The settings from the file, or the defaults.
    pub settings: Settings,
    /// What went wrong, to show to the user.
    pub problem: Option<SettingsError>,
}

/// Why the settings could not be read or saved.
#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    /// A newer version of the app wrote the file. It is read, but not changed.
    #[error("the settings were saved by a newer version of TypeWriter (format {version})")]
    NewerVersion {
        /// The version in the file.
        version: i64,
    },
    /// The file exists but can't be read. It is not changed.
    #[error("could not read {}: {source}", path.display())]
    Read {
        /// The settings file.
        path: PathBuf,
        /// The error of the system.
        source: io::Error,
    },
    /// The file can't be written, for example because the disk is full.
    #[error("could not write {}: {source}", path.display())]
    Write {
        /// The settings file.
        path: PathBuf,
        /// The error of the system.
        source: io::Error,
    },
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

/// A setting with a fixed list of values, each with a name in the file.
trait Choice: Copy + PartialEq + 'static {
    const NAMES: &'static [(Self, &'static str)];

    fn from_name(name: &str) -> Option<Self> {
        Self::NAMES
            .iter()
            .find(|(_, known)| *known == name)
            .map(|(value, _)| *value)
    }

    fn name(self) -> &'static str {
        Self::NAMES
            .iter()
            .find(|(value, _)| *value == self)
            .map(|(_, name)| *name)
            .expect("NAMES lists every value")
    }
}

impl Choice for Theme {
    const NAMES: &'static [(Self, &'static str)] = &[
        (Self::System, "system"),
        (Self::Light, "light"),
        (Self::Dark, "dark"),
    ];
}

impl Choice for Language {
    const NAMES: &'static [(Self, &'static str)] = &[
        (Self::System, "system"),
        (Self::English, "en"),
        (Self::Dutch, "nl"),
    ];
}

impl Choice for LogLevel {
    const NAMES: &'static [(Self, &'static str)] = &[(Self::Info, "info"), (Self::Debug, "debug")];
}

impl Choice for EditingMode {
    const NAMES: &'static [(Self, &'static str)] = &[
        (Self::Unset, "unset"),
        (Self::Visual, "visual"),
        (Self::Source, "source"),
    ];
}

impl SeedColor {
    fn from_name(name: &str) -> Option<Self> {
        if name == "system" {
            return Some(Self::System);
        }
        let digits = name.strip_prefix('#')?;
        if digits.len() != 6 || !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
            return None;
        }
        u32::from_str_radix(digits, 16).ok().map(Self::Rgb)
    }

    fn name(self) -> String {
        match self {
            Self::System => "system".to_owned(),
            Self::Rgb(color) => format!("#{color:06X}"),
        }
    }
}

/// Reads the settings from the app data directory `dir`, and creates the file
/// on first launch.
pub fn load(dir: &Path) -> Loaded {
    match read(dir) {
        Ok(document) => Loaded {
            settings: parse(&document),
            problem: None,
        },
        Err(problem) => Loaded {
            settings: Settings::default(),
            problem: Some(problem),
        },
    }
}

/// Changes settings and writes them to the app data directory `dir`.
///
/// The file is read again first, so changes that were made outside the app are
/// kept.
pub fn update(dir: &Path, change: impl FnOnce(&mut Settings)) -> Result<(), SettingsError> {
    let mut document = read(dir)?;
    let version = document.get("version").and_then(Item::as_integer);
    if let Some(version) = version.filter(|version| *version > VERSION) {
        return Err(SettingsError::NewerVersion { version });
    }
    let old = parse(&document);
    let mut new = old.clone();
    change(&mut new);
    write_changes(&mut document, &old, &new);
    write(dir, &document.to_string())
}

/// Reads the file. A missing file is created, and so is a damaged one after it
/// is set aside.
fn read(dir: &Path) -> Result<DocumentMut, SettingsError> {
    let path = dir.join(FILE_NAME);
    match fs::read(&path) {
        Ok(bytes) => {
            let text = str::from_utf8(&bytes).ok();
            if let Some(document) = text.and_then(|text| text.parse().ok()) {
                return Ok(document);
            }
            fs::rename(&path, free_invalid_path(dir))
                .map_err(|source| SettingsError::Write { path, source })?;
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(source) => return Err(SettingsError::Read { path, source }),
    }
    write(dir, DEFAULT_FILE)?;
    Ok(DEFAULT_FILE
        .parse()
        .expect("the default file is valid TOML"))
}

/// Writes the file in one step, so that a crash never leaves half a file.
fn write(dir: &Path, contents: &str) -> Result<(), SettingsError> {
    let path = dir.join(FILE_NAME);
    let temporary = dir.join(TEMPORARY_FILE_NAME);
    // A failed write can leave a file behind that is read-only
    let _ = fs::remove_file(&temporary);
    let result = fs::create_dir_all(dir)
        .and_then(|()| File::create(&temporary))
        .and_then(|mut file| {
            if let Ok(old) = fs::metadata(&path) {
                file.set_permissions(old.permissions())?;
            }
            file.write_all(contents.as_bytes())?;
            file.sync_all()
        })
        .and_then(|()| fs::rename(&temporary, &path));
    result.map_err(|source| SettingsError::Write { path, source })
}

/// The first name for a damaged file that is not in use: `settings.toml.invalid`,
/// `settings.toml.invalid.1`, and so on.
fn free_invalid_path(dir: &Path) -> PathBuf {
    iter::once(INVALID_FILE_NAME.to_owned())
        .chain((1..).map(|number| format!("{INVALID_FILE_NAME}.{number}")))
        .map(|name| dir.join(name))
        .find(|path| !path.exists())
        .expect("the numbers do not run out")
}

/// Writes only the settings that differ, so that everything else in the file
/// stays as it is, including comments and invalid values.
fn write_changes(document: &mut DocumentMut, old: &Settings, new: &Settings) {
    if new.theme != old.theme {
        set(document.as_table_mut(), "theme", new.theme.name());
    }
    if new.seed_color != old.seed_color {
        set(document.as_table_mut(), "seed-color", new.seed_color.name());
    }
    if new.language != old.language {
        set(document.as_table_mut(), "language", new.language.name());
    }
    if new.log_level != old.log_level {
        set(document.as_table_mut(), "log-level", new.log_level.name());
    }
    if new.beta_updates != old.beta_updates {
        set(document.as_table_mut(), "beta-updates", new.beta_updates);
    }
    if new.git_enabled != old.git_enabled {
        set(document.as_table_mut(), "git-enabled", new.git_enabled);
    }
    if new.editing_mode != old.editing_mode {
        set(
            document.as_table_mut(),
            "editing-mode",
            new.editing_mode.name(),
        );
    }
    if new.recent_projects != old.recent_projects {
        let paths: Array = new.recent_projects.iter().collect();
        set(document.as_table_mut(), "recent-projects", paths);
    }
    if new.shortcuts != old.shortcuts {
        write_shortcuts(document, &old.shortcuts, &new.shortcuts);
    }
}

fn write_shortcuts(
    document: &mut DocumentMut,
    old: &BTreeMap<String, String>,
    new: &BTreeMap<String, String>,
) {
    if !document.get("shortcuts").is_some_and(Item::is_table_like) {
        document.insert("shortcuts", Item::Table(Table::new()));
    }
    let table = document["shortcuts"]
        .as_table_like_mut()
        .expect("shortcuts was just made a table");

    for command in old.keys().filter(|command| !new.contains_key(*command)) {
        table.remove(command);
    }
    for (command, shortcut) in new {
        if old.get(command) != Some(shortcut) {
            set(table, command, shortcut);
        }
    }
}

/// Sets a value and keeps the spaces and the comments around the old one.
fn set(table: &mut dyn TableLike, key: &str, new: impl Into<Value>) {
    let mut new = new.into();
    if let Some(old) = table.get_mut(key).and_then(Item::as_value_mut) {
        *new.decor_mut() = old.decor().clone();
        *old = new;
    } else {
        table.insert(key, Item::Value(new));
    }
}

fn parse(document: &DocumentMut) -> Settings {
    Settings {
        theme: choice(document, "theme"),
        seed_color: text(document, "seed-color")
            .and_then(SeedColor::from_name)
            .unwrap_or_default(),
        language: choice(document, "language"),
        log_level: choice(document, "log-level"),
        beta_updates: flag(document, "beta-updates"),
        git_enabled: flag(document, "git-enabled"),
        editing_mode: choice(document, "editing-mode"),
        recent_projects: document
            .get("recent-projects")
            .and_then(strings)
            .unwrap_or_default(),
        shortcuts: document
            .get("shortcuts")
            .and_then(Item::as_table_like)
            .map(shortcuts)
            .unwrap_or_default(),
    }
}

fn text<'a>(document: &'a DocumentMut, key: &str) -> Option<&'a str> {
    document.get(key)?.as_str()
}

fn choice<T: Choice + Default>(document: &DocumentMut, key: &str) -> T {
    text(document, key)
        .and_then(T::from_name)
        .unwrap_or_default()
}

fn flag(document: &DocumentMut, key: &str) -> bool {
    document.get(key).and_then(Item::as_bool).unwrap_or(false)
}

fn strings(item: &Item) -> Option<Vec<String>> {
    item.as_array()?
        .iter()
        .map(|value| value.as_str().map(str::to_owned))
        .collect()
}

fn shortcuts(table: &dyn TableLike) -> BTreeMap<String, String> {
    table
        .iter()
        .filter_map(|(command, shortcut)| Some((command.to_owned(), shortcut.as_str()?.to_owned())))
        .collect()
}
