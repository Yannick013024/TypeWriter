//! The number of words on the title page (P1.3).

use typewriter_chicago_tests::{Pdf, render};

/// The number of words on the title page of a Dutch document.
#[track_caller]
fn count(pdf: &Pdf) -> usize {
    let line = pdf
        .lines
        .iter()
        .find_map(|line| line.text.strip_prefix("Aantal woorden: "));
    line.expect("no word count").parse().unwrap()
}

#[test]
fn the_title_page_shows_the_number_of_words() {
    let pdf = render("", "Vijf woorden in deze zin.");

    assert_eq!(count(&pdf), 5);
    assert_eq!(pdf.line("Aantal woorden: 5").page, 1);
    render("lang: \"en\"", "Two words.").assert_contains("Word count: 2");
}
