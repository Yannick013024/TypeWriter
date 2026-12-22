//! "Ibid." for a repeated citation (P1.3).

use typewriter_chicago_tests::{Pdf, Project};

const ENTRIES: &str = "@book{okely, author = {Okely, Judith}, date = {1983}, title = {Gypsies}}
@book{moss, author = {Moss, Kim}, date = {2011}, title = {Water}}";

/// Compiles `body` in Dutch with a bibliography.
fn cite(arguments: &str, body: &str) -> Pdf {
    let body = format!("{body}\n\n#bibliography(read(\"references.bib\", encoding: none))");
    Project::new()
        .file("references.bib", ENTRIES)
        .render(arguments, &body)
}

#[test]
fn a_repeated_citation_becomes_ibid() {
    let pdf = cite("", "Een @okely[80-86]. Twee @okely[82-83]. Drie @okely.");

    pdf.assert_contains("Een (Okely 1983, 80–86). Twee (ibid., 82–83). Drie (ibid.).");
}

#[test]
fn another_work_in_between_gives_the_full_citation() {
    let pdf = cite("", "Een @okely. Twee @moss. Drie @okely. Vier @okely.");

    pdf.assert_contains("Een (Okely 1983). Twee (Moss 2011). Drie (Okely 1983). Vier (ibid.).");
}

#[test]
fn next_to_another_citation_the_full_form_is_used() {
    let pdf = cite(
        "",
        "Een @okely. Twee @okely[5] @moss[7]. Drie @moss. Vier @moss.",
    );

    pdf.assert_contains(
        "Een (Okely 1983). Twee (Okely 1983, 5; Moss 2011, 7). Drie (Moss 2011). Vier (ibid.).",
    );
}
