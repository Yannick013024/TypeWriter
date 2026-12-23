//! Tables, boxes, figures and their source lines (P1.3).

use typewriter_chicago_tests::{Pdf, Project, render};

/// The vertical position of the line that starts with `text`.
#[track_caller]
fn top(pdf: &Pdf, text: &str) -> f64 {
    let lines = pdf.body(2);
    let line = lines.iter().find(|line| line.text.starts_with(text));
    line.unwrap_or_else(|| panic!("no line {text:?} in {lines:?}"))
        .top
}

#[test]
fn a_table_has_its_title_above_it() {
    let pdf = render("", "#illustration(table[Cel], title: [Reizen per jaar])");

    assert!(top(&pdf, "Tabel 1: Reizen per jaar") < top(&pdf, "Cel"));
}

#[test]
fn a_box_is_an_illustration_of_its_own_kind() {
    let body = "#illustration(kind: \"box\", title: [Werkwijze])[Inhoud]";

    let pdf = render("", body);
    assert!(top(&pdf, "Kader 1: Werkwijze") < top(&pdf, "Inhoud"));
    render("lang: \"en\"", body).assert_contains("Box 1: Werkwijze");
}

#[test]
fn a_figure_has_its_title_below_it_and_every_kind_its_own_numbers() {
    let pdf = render(
        "",
        "#illustration(table[Cel], title: [Een])
         #illustration(rect[Kaart], title: [Twee]) <kaart>
         #illustration(rect[Grafiek], title: [Drie])
         #illustration(kind: \"box\", title: [Vier])[Tekst]
         Zie @kaart.",
    );

    assert!(top(&pdf, "Kaart") < top(&pdf, "Figuur 1: Twee"));
    for title in [
        "Tabel 1: Een",
        "Figuur 2: Drie",
        "Kader 1: Vier",
        "Zie Figuur 1.",
    ] {
        pdf.assert_contains(title);
    }
}

#[test]
fn a_source_line_is_below_the_illustration_or_the_title_of_a_figure() {
    let body = "#illustration(table[Cel], title: [Een], source: [eigen telling])
        #illustration(rect[Kaart], title: [Twee], copied-from: [Atlas])";

    let pdf = render("", body);
    assert!(top(&pdf, "Cel") < top(&pdf, "Bron: eigen telling"));
    assert!(top(&pdf, "Figuur 1: Twee") < top(&pdf, "Uit: Atlas"));

    let pdf = render("lang: \"en\"", body);
    pdf.assert_contains("Source: eigen telling");
    pdf.assert_contains("In: Atlas");
}

#[test]
fn a_citation_in_a_source_line_is_complete_and_has_no_parentheses() {
    let pdf = Project::new()
        .file(
            "references.bib",
            "@book{b, author = {Moss, Kim}, date = {2011}, title = {Water}}
             @book{a, author = {Moss, Kim}, date = {2011}, title = {Vuur}}",
        )
        .render(
            "",
            "Tekst @b. #illustration(table[Cel], title: [Een], copied-from: [@b[Tabel 4.2, 103]])
             #illustration(rect[Kaart], title: [Twee], source: [@b en @a])
             Meer @a.
             #bibliography(read(\"references.bib\", encoding: none))",
        );

    pdf.assert_contains("Tekst (Moss 2011b).");
    pdf.assert_contains("Uit: Moss 2011b, Tabel 4.2, 103");
    pdf.assert_contains("Bron: Moss 2011b en Moss 2011a");
}

#[test]
fn a_blank_line_surrounds_an_illustration() {
    let pdf = render(
        "",
        "Voor.\n\n#illustration(table[Cel], title: [Een], source: [Telling])\n\nNa.",
    );

    assert!((top(&pdf, "Tabel 1") - top(&pdf, "Voor.") - 2.0 * 20.7).abs() < 0.5);
    assert!((top(&pdf, "Na.") - top(&pdf, "Bron:") - 2.0 * 20.7).abs() < 0.5);
}

#[test]
fn a_table_inside_something_else_can_be_marked_as_a_table() {
    let pdf = render(
        "",
        "#illustration(kind: table, title: [Een], pad(x: 1cm, table[Cel]))",
    );

    assert!(top(&pdf, "Tabel 1: Een") < top(&pdf, "Cel"));
}

#[test]
fn a_source_line_directly_follows_the_table() {
    let pdf = render(
        "",
        "#illustration(table[Cel], title: [Een], source: [Telling])",
    );

    let distance = top(&pdf, "Bron:") - top(&pdf, "Cel");
    assert!(distance < 1.7 * 20.7, "{distance} pt");
}
