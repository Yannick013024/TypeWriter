//! The app settings, stored in `settings.toml`.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use toml_edit::{Array, DocumentMut, Item, Table, TableLike, value};

const FILE_NAME: &str = "settings.toml";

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
pub fn load(dir: &Path) -> Settings {
    parse(&read(dir))
}

/// Changes settings and writes them to the app data directory `dir`.
///
/// The file is read again first, so changes that were made outside the app are
/// kept.
pub fn update(dir: &Path, change: impl FnOnce(&mut Settings)) {
    let mut document = read(dir);
    let mut settings = parse(&document);
    change(&mut settings);
    write_into(&mut document, &settings);
    fs::write(dir.join(FILE_NAME), document.to_string()).unwrap();
}

fn read(dir: &Path) -> DocumentMut {
    let path = dir.join(FILE_NAME);
    if !path.exists() {
        fs::create_dir_all(dir).unwrap();
        fs::write(&path, DEFAULT_FILE).unwrap();
    }
    fs::read_to_string(&path).unwrap().parse().unwrap()
}

fn write_into(document: &mut DocumentMut, settings: &Settings) {
    document["theme"] = value(settings.theme.name());
    document["seed-color"] = value(settings.seed_color.name());
    document["language"] = value(settings.language.name());
    document["log-level"] = value(settings.log_level.name());
    document["beta-updates"] = value(settings.beta_updates);
    document["git-enabled"] = value(settings.git_enabled);
    document["editing-mode"] = value(settings.editing_mode.name());
    document["recent-projects"] = value(settings.recent_projects.iter().collect::<Array>());
    document["shortcuts"] = Item::Table(settings.shortcuts.iter().collect::<Table>());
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
