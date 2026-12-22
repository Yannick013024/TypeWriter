//! Page layout of both variants (P1.3).

use typewriter_chicago_tests::{Line, assert_close, render};

#[test]
fn the_title_is_alone_on_the_first_page() {
    let pdf = render("", "De tekst begint hier.");

    assert_eq!(pdf.line("Reizen en regels").page, 1);
    assert_eq!(pdf.line("De tekst begint hier.").page, 2);
}

/// The height of the letters in a line.
fn size(line: &Line) -> f64 {
    line.bottom - line.top
}

#[test]
fn the_title_is_larger_than_the_text() {
    let pdf = render("", "De tekst begint hier.");

    let title = size(pdf.line("Reizen en regels"));
    let text = size(pdf.line("De tekst begint hier."));
    assert!(title > text + 2.0, "title {title}, text {text}");
}

#[test]
fn the_title_is_bold() {
    let pdf = render("", "Tekst.");

    assert!(
        pdf.markup.contains("<b>Reizen en regels</b>"),
        "{}",
        pdf.markup
    );
}
