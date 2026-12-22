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

#[test]
fn the_subtitle_is_smaller_than_the_title_but_larger_than_the_text() {
    let pdf = render("subtitle: [Een ondertitel]", "Tekst.");

    let title = size(pdf.line("Reizen en regels"));
    let subtitle = size(pdf.line("Een ondertitel"));
    let text = size(pdf.line("Tekst."));
    assert!(
        title > subtitle + 2.0 && subtitle > text + 2.0,
        "title {title}, subtitle {subtitle}, text {text}"
    );
}

#[test]
fn the_title_page_shows_the_author() {
    let pdf = render("", "Tekst.");

    assert_eq!(pdf.line("Sam Voorbeeld").page, 1);
}

#[test]
fn the_title_page_shows_the_student_number() {
    let pdf = render(r#"student-number: "s0000000""#, "Tekst.");

    assert_eq!(pdf.line("Studentnummer: s0000000").page, 1);
}

#[test]
fn a_missing_student_number_leaves_out_its_line() {
    let pdf = render("", "Tekst.");

    assert!(!pdf.text().contains("Studentnummer"), "{}", pdf.text());
}

#[test]
fn the_text_uses_the_bundled_font_at_12_pt() {
    let pdf = render("", "Tekst van het essay.");

    let line = pdf.markup.lines().find(|line| line.contains("Tekst van"));
    let line = line.unwrap();
    assert!(line.contains(r#"font="12 TeXGyreTermes""#), "{line}");
}

/// Two paragraphs of several lines each, followed by a short one.
const PARAGRAPHS: &str = "#lorem(60)\n\n#lorem(60)\n\nSlot.";

#[test]
fn lines_are_20_7_pt_apart_also_between_paragraphs() {
    let pdf = render("", PARAGRAPHS);

    let lines = pdf.page(2);
    assert!(lines.len() > 8);
    for pair in lines.windows(2) {
        assert_close(pair[1].bottom - pair[0].bottom, 20.7);
    }
}
