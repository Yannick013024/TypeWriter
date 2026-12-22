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
