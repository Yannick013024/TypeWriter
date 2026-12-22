//! Protects the repository layout described in `spec/tech-stack.md` (P1.1).

use std::path::Path;

const AREAS: [&str; 12] = [
    "check",
    "compile",
    "git",
    "history",
    "ide",
    "packs",
    "platform",
    "project",
    "refs",
    "spell",
    "wordcount",
    "world",
];

fn missing(paths: impl Iterator<Item = String>) -> Vec<String> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    paths.filter(|path| !crates.join(path).is_file()).collect()
}

#[test]
fn every_crate_has_a_readme() {
    let readmes = AREAS
        .iter()
        .chain(&["bridge"])
        .flat_map(|area| ["Cargo.toml", "README.md"].map(|file| format!("tw-{area}/{file}")));

    assert_eq!(missing(readmes), Vec::<String>::new());
}

#[test]
fn the_bridge_has_a_module_for_every_area() {
    let modules = AREAS
        .iter()
        .map(|area| format!("tw-bridge/src/api/{area}.rs"));

    assert_eq!(missing(modules), Vec::<String>::new());
}

#[test]
fn every_module_of_the_bridge_is_compiled() {
    let list = include_str!("../src/api/mod.rs");

    for area in AREAS {
        let line = format!("pub mod {area};");
        assert!(list.lines().any(|found| found == line), "no {line}");
    }
}
