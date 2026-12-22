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

#[test]
fn citations_in_a_footnote_follow_the_text() {
    let pdf = cite(
        "",
        "Een @okely[4]. Twee.#footnote[Zie @okely[5].] Drie @okely. Vier.#footnote[Zie @moss.] \\
         Vijf @okely.",
    );

    pdf.assert_contains("Een (Okely 1983, 4).");
    pdf.assert_contains("Drie (ibid.).");
    pdf.assert_contains("Vijf (Okely 1983).");
    pdf.assert_contains("Zie (ibid., 5).");
    pdf.assert_contains("Zie (Moss 2011).");
}

#[test]
fn citations_with_the_name_in_the_sentence_stay_complete() {
    let pdf = cite(
        "",
        "#cite(<okely>, form: \"prose\", supplement: [3]). Twee @okely[4]. \
         #cite(<okely>, form: \"prose\") en #cite(<moss>, form: \"author\") stelt \
         #cite(<moss>, form: \"year\").",
    );

    pdf.assert_contains("Okely (1983, 3). Twee (ibid., 4). Okely (1983) en Moss stelt 2011.");
}

#[test]
fn ibid_works_inside_other_elements() {
    let pdf = cite(
        "variant: \"thesis\"",
        "= Een\nTekst @okely. _Schuin @okely[1]._ *Vet @okely[2].*\n
         #set text(fill: blue)\n\n- Punt @okely[3].\n\n+ Nummer @okely[4].\n\n\
         #quote(block: true)[Citaat @okely[5].]\n\n== Kop @okely[6] <kop>\n\nZie @kop.",
    );

    for page in 1..=6 {
        pdf.assert_contains(&format!("(ibid., {page})"));
    }
}

/// Such a citation puts a work in the bibliography that is typed by hand in the
/// text. For the reader that work is the last one mentioned, so "ibid." after it
/// would point to the wrong source.
#[test]
fn an_invisible_citation_breaks_the_chain() {
    let pdf = cite(
        "",
        "Een @okely[5]. (Smit in Moss 2011, 27)#cite(<moss>, form: none) Twee @okely[9]. \
         Drie @okely.",
    );

    pdf.assert_contains("(Okely 1983, 5). (Smit in Moss 2011, 27) Twee (Okely 1983, 9).");
    pdf.assert_contains("Drie (ibid.).");
    pdf.assert_contains("Moss, Kim. 2011. Water.");
}

#[test]
fn after_text_that_the_template_cannot_read_a_citation_is_complete() {
    let pdf = cite(
        "",
        "Een @okely[5]. #context [Twee @moss[6].] Drie @okely[7]. Vier @okely.",
    );

    pdf.assert_contains("Twee (Moss 2011, 6). Drie (Okely 1983, 7). Vier (ibid.).");
}

#[test]
fn only_a_hyphen_between_numbers_becomes_a_dash() {
    let pdf = cite(
        "",
        "Een @okely[12-14, eind-noot 4, A-1]. Twee @okely[15-16, eind-noot 5, A-2].",
    );

    pdf.assert_contains("(Okely 1983, 12–14, eind-noot 4, A-1)");
    pdf.assert_contains("(ibid., 15–16, eind-noot 5, A-2)");
}

#[test]
fn ibid_works_inside_boxes_and_blocks() {
    let pdf = cite(
        "",
        "Een @okely. #block[Twee @okely[1].] #box[Drie @okely[2].] #pad(x: 1cm)[Vier @okely[3].]",
    );

    for page in 1..=3 {
        pdf.assert_contains(&format!("(ibid., {page})"));
    }
}

#[test]
fn an_invisible_citation_leaves_no_trace_next_to_another() {
    let pdf = cite(
        "",
        "(Smit in Moss 2011, 27)#cite(<moss>, form: none) @okely[9]. Twee @okely.",
    );

    pdf.assert_contains("(Smit in Moss 2011, 27) (Okely 1983, 9). Twee");
    pdf.assert_contains("Moss, Kim. 2011. Water.");
}
