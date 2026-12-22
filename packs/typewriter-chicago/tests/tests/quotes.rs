//! Quotations in the text and block quotations (P1.3).

use typewriter_chicago_tests::render;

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
