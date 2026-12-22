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
