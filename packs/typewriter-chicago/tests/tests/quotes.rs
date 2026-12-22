//! Quotations in the text and block quotations (P1.3).

use typewriter_chicago_tests::{assert_close, render};

#[test]
fn a_quotation_has_single_marks_in_both_languages() {
    for language in ["nl", "en"] {
        let pdf = render(
            &format!("lang: \"{language}\""),
            "Zij zegt: #quote[Jan's reis].",
        );

        assert_eq!(pdf.body(2)[0].text, "Zij zegt: ‘Jan’s reis’.", "{language}");
    }
}

#[test]
fn quotations_inside_a_quotation_alternate() {
    let pdf = render("", "#quote[een #quote[twee #quote[drie]] vier]");

    assert_eq!(pdf.body(2)[0].text, "‘een “twee ‘drie’” vier’");
}

const BLOCK: &str = "Voor.\n\n#quote(block: true)[#lorem(40) #quote[los woord].]\n\nNa.";

#[test]
fn a_block_quotation_is_indented_on_both_sides() {
    let pdf = render("justify: true", BLOCK);

    let lines = pdf.body(2);
    let quotation = &lines[1..lines.len() - 1];
    assert!(quotation.len() > 2);
    for line in quotation {
        assert_close(line.left, 108.0);
        assert!(line.right < 595.3 - 108.0 + 3.0, "{line:?}");
    }
}

#[test]
fn a_blank_line_surrounds_a_block_quotation() {
    let pdf = render("", BLOCK);

    let lines = pdf.body(2);
    let last = lines.len() - 1;
    assert_close(lines[1].bottom - lines[0].bottom, 2.0 * 20.7);
    assert_close(lines[last].bottom - lines[last - 1].bottom, 2.0 * 20.7);
}

#[test]
fn a_block_quotation_has_no_marks_but_keeps_those_inside() {
    let pdf = render("", BLOCK);

    let text = pdf.text();
    assert!(!text.contains("‘Lorem"), "{text}");
    assert!(text.contains("‘los woord’."), "{text}");
}

#[test]
fn quotations_are_upright() {
    let pdf = render("", &format!("#quote[een woord]\n\n{BLOCK}"));

    assert!(!pdf.markup.contains("<i>"), "{}", pdf.markup);
}
