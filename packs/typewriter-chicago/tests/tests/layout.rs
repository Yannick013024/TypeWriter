//! Page layout of both variants (P1.3).

use typewriter_chicago_tests::{assert_close, render};

#[test]
fn the_title_is_alone_on_the_first_page() {
    let pdf = render("", "De tekst begint hier.");

    assert_eq!(pdf.line("Reizen en regels").page, 1);
    assert_eq!(pdf.line("De tekst begint hier.").page, 2);
}
