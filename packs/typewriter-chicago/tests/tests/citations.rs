//! Citations in the text and entries in the bibliography (P1.3).

use typewriter_chicago_tests::{Pdf, Project};

/// Compiles `body` in English, followed by a bibliography with `entries`.
fn cite(entries: &str, body: &str) -> Pdf {
    cite_with("lang: \"en\"", entries, body)
}

fn cite_with(arguments: &str, entries: &str, body: &str) -> Pdf {
    let body = format!("{body}\n\n#bibliography(read(\"references.bib\", encoding: none))");
    Project::new()
        .file("references.bib", entries)
        .render(arguments, &body)
}

const POLLAN: &str = "@book{pollan,
  author = {Pollan, Michael}, date = {2006},
  title = {The Omnivore's Dilemma: A Natural History of Four Meals},
  publisher = {Penguin}, location = {New York},
}";

#[test]
fn book_in_the_text() {
    cite(POLLAN, "@pollan[99-100] @pollan").assert_contains("(Pollan 2006, 99–100; Pollan 2006)");
}

#[test]
fn book_in_the_bibliography() {
    let pdf = cite(POLLAN, "@pollan");

    pdf.assert_contains(
        "Pollan, Michael. 2006. The Omnivore’s Dilemma: A Natural History of Four Meals. \
         New York: Penguin.",
    );
    assert!(pdf.markup.contains("<i>The Omnivore’s Dilemma"));
}
