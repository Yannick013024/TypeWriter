//! Compares the starter documents with pages that were approved by eye (P1.3).
//!
//! To approve a new look, run the tests with `APPROVE=1`, look at the PDFs in
//! `approved/` and commit them.

use std::path::{Path, PathBuf};
use std::process::Command;

use typewriter_chicago_tests::{Project, pack};

/// The pages of a PDF as grey pixels, drawn by Poppler.
fn pixels(pdf: &Path) -> Vec<u8> {
    let output = Command::new("pdftoppm")
        .args(["-gray", "-r", "50"])
        .arg(pdf)
        .output()
        .unwrap();
    assert!(output.status.success(), "can't draw {pdf:?}");
    output.stdout
}

/// Fails if more than 1 in 100,000 pixels clearly differs from the approved pages.
#[track_caller]
fn check(name: &str) {
    let project = Project::new();
    let template = pack().join("template");
    std::fs::copy(
        template.join("references.bib"),
        project.path().join("references.bib"),
    )
    .unwrap();
    let document = std::fs::read_to_string(template.join(format!("{name}.typ"))).unwrap();
    let new = project.try_compile(&document).unwrap();
    let approved: PathBuf = pack().join(format!("tests/approved/{name}.pdf"));
    if std::env::var_os("APPROVE").is_some() {
        std::fs::create_dir_all(approved.parent().unwrap()).unwrap();
        std::fs::copy(&new, &approved).unwrap();
    }

    let (new, old) = (pixels(&new), pixels(&approved));

    assert_eq!(new.len(), old.len(), "{name}: another number of pages");
    let different = new
        .iter()
        .zip(&old)
        .filter(|(a, b)| a.abs_diff(**b) > 64)
        .count();
    assert!(
        different * 100_000 <= new.len(),
        "{name}: {different} pixels differ"
    );
}

#[test]
fn the_essay_looks_as_approved() {
    check("short-essay");
}

#[test]
fn the_thesis_looks_as_approved() {
    check("thesis");
}
