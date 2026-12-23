//! Tests for `settings.toml` (P1.1).

mod support;

use std::collections::BTreeMap;
use std::fs::{self, File, Permissions};
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::Path;

use support::TempDir;
use tw_platform::settings::{
    self, EditingMode, Language, LogLevel, SeedColor, Settings, SettingsError, Theme,
};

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

const CUSTOM_FILE: &str = r##"version = 1
theme = "dark"
seed-color = "#00695C"
language = "nl"
log-level = "debug"
beta-updates = true
git-enabled = true
editing-mode = "visual"
recent-projects = ["/home/me/essay", "/home/me/thesis"]

[shortcuts]
"file.export" = "Ctrl+E"
"##;

fn custom_settings() -> Settings {
    Settings {
        theme: Theme::Dark,
        seed_color: SeedColor::Rgb(0x0000_695C),
        language: Language::Dutch,
        log_level: LogLevel::Debug,
        beta_updates: true,
        git_enabled: true,
        editing_mode: EditingMode::Visual,
        recent_projects: vec!["/home/me/essay".into(), "/home/me/thesis".into()],
        shortcuts: BTreeMap::from([("file.export".into(), "Ctrl+E".into())]),
    }
}

#[test]
fn every_key_is_read() {
    let dir = TempDir::new();
    fs::write(dir.path().join("settings.toml"), CUSTOM_FILE).unwrap();

    assert_eq!(settings::load(dir.path()).settings, custom_settings());
}

#[test]
fn an_invalid_value_falls_back_to_the_default_of_that_key() {
    let cases = [
        "theme = \"purple\"",
        "seed-color = \"teal\"",
        "seed-color = \"#00695\"",
        "seed-color = \"#+0695C\"",
        "seed-color = \"#00695C80\"",
        "language = 3",
        "log-level = \"loud\"",
        "beta-updates = \"yes\"",
        "git-enabled = 1",
        "editing-mode = []",
        "recent-projects = [\"/home/me/essay\", 3]",
        "shortcuts = \"none\"",
        "[shortcuts]\n\"file.export\" = 3",
    ];
    for case in cases {
        let dir = TempDir::new();
        fs::write(dir.path().join("settings.toml"), case).unwrap();

        assert_eq!(
            settings::load(dir.path()).settings,
            Settings::default(),
            "{case}"
        );
    }
}

#[test]
fn every_key_survives_a_round_trip() {
    let dir = TempDir::new();

    settings::update(dir.path(), |settings| *settings = custom_settings()).unwrap();

    assert_eq!(settings::load(dir.path()).settings, custom_settings());
}

#[test]
fn a_write_changes_only_the_changed_settings() {
    const BEFORE: &str = r##"# My settings
version = 1
theme = "light"   # easier to read
seed-color = "#00695c"
language = "klingon"
from-the-future = [1, 2]

# My own keys
[shortcuts]
"file.export" = "Ctrl+E" # E for export
"file.save" = "Ctrl+S"
"edit.undo" = 5

[other-tool]
key = "value"
"##;
    const AFTER: &str = r##"# My settings
version = 1
theme = "dark"   # easier to read
seed-color = "#00695c"
language = "klingon"
from-the-future = [1, 2]
git-enabled = true

# My own keys
[shortcuts]
"file.export" = "Ctrl+Shift+E" # E for export
"edit.undo" = 5
"file.open" = "Ctrl+O"

[other-tool]
key = "value"
"##;
    let dir = TempDir::new();
    let path = dir.path().join("settings.toml");
    fs::write(&path, BEFORE).unwrap();

    settings::update(dir.path(), |settings| {
        settings.theme = Theme::Dark;
        settings.git_enabled = true;
        settings.shortcuts.remove("file.save");
        for (command, shortcut) in [("file.export", "Ctrl+Shift+E"), ("file.open", "Ctrl+O")] {
            settings.shortcuts.insert(command.into(), shortcut.into());
        }
    })
    .unwrap();

    assert_eq!(fs::read_to_string(&path).unwrap(), AFTER);
}

#[test]
fn a_shortcut_can_be_saved_when_shortcuts_is_not_a_table() {
    let dir = TempDir::new();
    let path = dir.path().join("settings.toml");
    fs::write(&path, "shortcuts = \"none\"\ntheme = \"dark\"\n").unwrap();

    settings::update(dir.path(), |settings| {
        settings
            .shortcuts
            .insert("file.export".into(), "Ctrl+E".into());
    })
    .unwrap();

    let saved = settings::load(dir.path()).settings;
    assert_eq!(saved.shortcuts["file.export"], "Ctrl+E");
    assert_eq!(saved.theme, Theme::Dark);
}

#[test]
fn a_new_shortcut_keeps_the_others_in_an_inline_table() {
    let dir = TempDir::new();
    let path = dir.path().join("settings.toml");
    fs::write(&path, "shortcuts = { \"file.save\" = \"Ctrl+S\" }\n").unwrap();

    settings::update(dir.path(), |settings| {
        settings
            .shortcuts
            .insert("file.export".into(), "Ctrl+E".into());
    })
    .unwrap();

    let saved = settings::load(dir.path()).settings.shortcuts;
    let expected = [("file.export", "Ctrl+E"), ("file.save", "Ctrl+S")];
    assert_eq!(saved, expected.map(|(k, v)| (k.into(), v.into())).into());
}

#[test]
fn a_file_that_is_not_toml_is_set_aside() {
    // Broken syntax, and bytes that are not even text
    for damaged in [&b"theme = "[..], &b"\xff\xfe\x00"[..]] {
        let dir = TempDir::new();
        let path = dir.path().join("settings.toml");
        fs::write(&path, damaged).unwrap();

        assert_eq!(settings::load(dir.path()).settings, Settings::default());
        let set_aside = fs::read(dir.path().join("settings.toml.invalid")).unwrap();
        assert_eq!(set_aside, damaged);
        assert_eq!(fs::read_to_string(&path).unwrap(), DEFAULT_FILE);
    }
}

#[test]
fn an_earlier_damaged_file_is_not_overwritten() {
    let dir = TempDir::new();
    for damaged in ["first =", "second =", "third ="] {
        fs::write(dir.path().join("settings.toml"), damaged).unwrap();
        settings::load(dir.path());
    }

    let contents = ["", ".1", ".2"].map(|number| {
        let name = format!("settings.toml.invalid{number}");
        fs::read_to_string(dir.path().join(name)).unwrap_or_default()
    });
    assert_eq!(contents, ["first =", "second =", "third ="]);
}

#[test]
fn a_file_from_a_newer_version_is_read_but_never_overwritten() {
    const NEWER: &str = "version = 2\ntheme = \"dark\"\nlanguage = \"fr\"\n";
    let dir = TempDir::new();
    let path = dir.path().join("settings.toml");
    fs::write(&path, NEWER).unwrap();

    assert_eq!(settings::load(dir.path()).settings.theme, Theme::Dark);
    let result = settings::update(dir.path(), |settings| settings.theme = Theme::Light);

    assert!(
        matches!(result, Err(SettingsError::NewerVersion { version: 2 })),
        "{result:?}"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), NEWER);
}

/// Runs `test` while the permissions of `path` are `mode`.
fn with_permissions(path: &Path, mode: u32, test: impl FnOnce()) {
    let before = fs::metadata(path).unwrap().permissions();
    fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
    let result = catch_unwind(AssertUnwindSafe(test));
    fs::set_permissions(path, before).unwrap();
    if let Err(panic) = result {
        resume_unwind(panic);
    }
}

#[test]
fn a_read_only_directory_gives_defaults_with_a_problem() {
    let dir = TempDir::new();

    with_permissions(dir.path(), 0o555, || {
        let loaded = settings::load(dir.path());

        assert_eq!(loaded.settings, Settings::default());
        let problem = loaded.problem.expect("a problem").to_string();
        assert!(problem.contains("settings.toml"), "{problem}");
    });
}

#[test]
fn an_unreadable_file_gives_defaults_and_is_left_alone() {
    let dir = TempDir::new();
    let path = dir.path().join("settings.toml");
    fs::write(&path, CUSTOM_FILE).unwrap();

    with_permissions(&path, 0o000, || {
        let loaded = settings::load(dir.path());

        assert_eq!(loaded.settings, Settings::default());
        assert!(loaded.problem.is_some());
    });
    assert_eq!(fs::read_to_string(&path).unwrap(), CUSTOM_FILE);
}

#[test]
fn saving_in_a_read_only_directory_is_an_error() {
    let dir = TempDir::new();
    let path = dir.path().join("settings.toml");
    fs::write(&path, CUSTOM_FILE).unwrap();

    with_permissions(dir.path(), 0o555, || {
        let result = settings::update(dir.path(), |settings| settings.theme = Theme::Light);

        assert!(result.is_err());
    });
    assert_eq!(fs::read_to_string(&path).unwrap(), CUSTOM_FILE);
}

#[test]
fn a_write_replaces_the_file_in_one_step() {
    let dir = TempDir::new();
    let path = dir.path().join("settings.toml");
    fs::write(&path, CUSTOM_FILE).unwrap();
    let mut opened_before = File::open(&path).unwrap();

    settings::update(dir.path(), |settings| settings.theme = Theme::Light).unwrap();

    // A reader that was busy still sees the whole old file
    let mut contents = String::new();
    opened_before.read_to_string(&mut contents).unwrap();
    assert_eq!(contents, CUSTOM_FILE);
    // and nothing else is left behind
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn reading_never_changes_the_file() {
    let dir = TempDir::new();
    let path = dir.path().join("settings.toml");
    let unusual = "theme=\"purple\"\n\n\n# note\nunknown = 1";
    fs::write(&path, unusual).unwrap();

    settings::load(dir.path());

    assert_eq!(fs::read_to_string(&path).unwrap(), unusual);
}

#[test]
fn a_comment_above_a_changed_setting_survives() {
    let dir = TempDir::new();
    let path = dir.path().join("settings.toml");
    let before =
        "# I like dark\ntheme = \"light\"\n\n[shortcuts]\n# export\n\"file.export\" = \"A\"\n";
    fs::write(&path, before).unwrap();

    settings::update(dir.path(), |settings| {
        settings.theme = Theme::Dark;
        settings.shortcuts.insert("file.export".into(), "B".into());
    })
    .unwrap();

    let after = before.replace("light", "dark").replace("\"A\"", "\"B\"");
    assert_eq!(fs::read_to_string(&path).unwrap(), after);
}

#[test]
fn a_write_keeps_the_file_permissions() {
    let dir = TempDir::new();
    let path = dir.path().join("settings.toml");
    fs::write(&path, CUSTOM_FILE).unwrap();
    fs::set_permissions(&path, Permissions::from_mode(0o600)).unwrap();

    settings::update(dir.path(), |settings| settings.theme = Theme::Light).unwrap();

    let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(format!("{mode:o}"), "600");
}

#[test]
fn a_leftover_of_a_failed_write_does_not_block_the_next_one() {
    let dir = TempDir::new();
    let leftover = dir.path().join("settings.toml.tmp");
    fs::write(&leftover, "half a fi").unwrap();
    fs::set_permissions(&leftover, Permissions::from_mode(0o444)).unwrap();

    let result = settings::update(dir.path(), |settings| settings.theme = Theme::Dark);

    assert!(result.is_ok(), "{result:?}");
    assert_eq!(settings::load(dir.path()).settings.theme, Theme::Dark);
}
