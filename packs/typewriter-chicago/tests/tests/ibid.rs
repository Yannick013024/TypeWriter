//! "Ibid." for a repeated citation (P1.3).

use typewriter_chicago_tests::cite_with;

const ENTRIES: &str = "@book{okely, author = {Okely, Judith}, date = {1983}, title = {Gypsies}}
@book{moss, author = {Moss, Kim}, date = {2011}, title = {Water}}";

#[test]
fn a_repeated_citation_becomes_ibid() {
    let pdf = cite_with(
        "",
        ENTRIES,
        "Een @okely[80-86]. Twee @okely[82-83]. Drie @okely.",
    );

    pdf.assert_contains("Een (Okely 1983, 80–86). Twee (ibid., 82–83). Drie (ibid.).");
}

#[test]
fn another_work_in_between_gives_the_full_citation() {
    let pdf = cite_with(
        "",
        ENTRIES,
        "Een @okely. Twee @moss. Drie @okely. Vier @okely.",
    );

    pdf.assert_contains("Een (Okely 1983). Twee (Moss 2011). Drie (Okely 1983). Vier (ibid.).");
}

#[test]
fn next_to_another_citation_the_full_form_is_used() {
    let pdf = cite_with(
        "",
        ENTRIES,
        "Een @okely. Twee @okely[5] @moss[7]. Drie @moss. Vier @moss.",
    );

    pdf.assert_contains(
        "Een (Okely 1983). Twee (Okely 1983, 5; Moss 2011, 7). Drie (Moss 2011). Vier (ibid.).",
    );
}

#[test]
fn citations_in_a_footnote_follow_the_text() {
    let pdf = cite_with(
        "",
        ENTRIES,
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
fn a_repeated_citation_with_the_name_in_the_sentence_becomes_ibid() {
    let pdf = cite_with(
        "",
        ENTRIES,
        "#cite(<okely>, form: \"prose\", supplement: [80-86]). Twee @okely[82]. \
         #cite(<okely>, form: \"prose\", supplement: [84-85]) en #cite(<okely>, form: \"prose\"). \
         #cite(<moss>, form: \"prose\"). #cite(<okely>, form: \"prose\").",
    );

    pdf.assert_contains(
        "Okely (1983, 80–86). Twee (ibid., 82). Okely (ibid., 84–85) en Okely (ibid.).",
    );
    pdf.assert_contains("Moss (2011). Okely (1983).");
}

/// The name can also stand earlier in the sentence. As everywhere in Typst, the
/// writer types the parentheses around a year.
#[test]
fn a_year_keeps_its_pages_and_becomes_ibid_when_repeated() {
    let year = |pages: &str| format!("(#cite(<okely>, form: \"year\", supplement: [{pages}]))");
    let body = format!(
        "Okely zegt {}. Dan {}. Dan @okely[3]. In #cite(<okely>, form: \"year\") niet. \
         #illustration(table[a], title: [T], source: cite(<okely>, form: \"year\", supplement: [7-8]))",
        year("80-86"),
        year("82"),
    );

    let pdf = cite_with("", ENTRIES, &body);

    pdf.assert_contains("Okely zegt (1983, 80–86). Dan (ibid., 82). Dan (ibid., 3). In 1983 niet.");
    pdf.assert_contains("Bron: 1983, 7–8");
}

/// The letter belongs to the year, not to the pages.
#[test]
fn a_year_with_a_letter_and_pages_has_one_letter() {
    let file = "@book{gypsies, author = {Okely, Judith}, date = {1983}, title = {Gypsies}}
      @book{markets, author = {Okely, Judith}, date = {1983}, title = {Markets}}";

    let pdf = cite_with(
        "",
        file,
        "Okely zegt (#cite(<markets>, form: \"year\", supplement: [5])). Dan @gypsies.",
    );

    pdf.assert_contains("Okely zegt (1983b, 5). Dan (Okely 1983a).");
}

#[test]
fn a_name_alone_is_not_a_citation_that_ibid_can_point_to() {
    let pdf = cite_with(
        "",
        ENTRIES,
        "#cite(<okely>, form: \"author\") zegt @okely[1]. #cite(<okely>, form: \"author\") zegt \
         ook @okely[2]. #cite(<moss>, form: \"author\") niet @okely[3].",
    );

    pdf.assert_contains(
        "Okely zegt (Okely 1983, 1). Okely zegt ook (ibid., 2). Moss niet (Okely 1983, 3).",
    );
}

#[test]
fn ibid_works_inside_other_elements() {
    let pdf = cite_with(
        "variant: \"thesis\"",
        ENTRIES,
        "= Een\nTekst @okely. _Schuin @okely[1]._ *Vet @okely[2].*\n
         #set text(fill: blue)\n\n- Punt @okely[3].\n\n+ Nummer @okely[4].\n\n\
         #quote(block: true)[Citaat @okely[5].]\n\n== Kop @okely[6] <kop>\n\nZie @kop.",
    );

    for page in 1..=6 {
        pdf.assert_contains(&format!("(ibid., {page})"));
    }
}

#[test]
fn ibid_works_in_a_list_with_typed_numbers() {
    let pdf = cite_with(
        "",
        ENTRIES,
        "Een @okely.\n\n3. Twee @okely[1].\n4. Drie @okely[2].",
    );

    pdf.assert_contains("3. Twee (ibid., 1). 4. Drie (ibid., 2).");
}

/// Such a citation puts a work in the bibliography that is typed by hand in the
/// text. For the reader that work is the last one mentioned, so "ibid." after it
/// would point to the wrong source.
#[test]
fn an_invisible_citation_breaks_the_chain() {
    let pdf = cite_with(
        "",
        ENTRIES,
        "Een @okely[5]. (Smit in Moss 2011, 27)#cite(<moss>, form: none) Twee @okely[9]. \
         Drie @okely.",
    );

    pdf.assert_contains("(Okely 1983, 5). (Smit in Moss 2011, 27) Twee (Okely 1983, 9).");
    pdf.assert_contains("Drie (ibid.).");
    pdf.assert_contains("Moss, Kim. 2011. Water.");
}

#[test]
fn after_text_that_the_template_cannot_read_a_citation_is_complete() {
    let pdf = cite_with(
        "",
        ENTRIES,
        "Een @okely[5]. #context [Twee @moss[6].] Drie @okely[7]. Vier @okely.",
    );

    pdf.assert_contains("Twee (Moss 2011, 6). Drie (Okely 1983, 7). Vier (ibid.).");
}

#[test]
fn only_a_hyphen_between_numbers_becomes_a_dash() {
    let pdf = cite_with(
        "",
        ENTRIES,
        "Een @okely[12-14, eind-noot 4, A-1]. Twee @okely[15-16, eind-noot 5, A-2].",
    );

    pdf.assert_contains("(Okely 1983, 12–14, eind-noot 4, A-1)");
    pdf.assert_contains("(ibid., 15–16, eind-noot 5, A-2)");
}

#[test]
fn ibid_works_inside_boxes_and_blocks() {
    let pdf = cite_with(
        "",
        ENTRIES,
        "Een @okely. #block[Twee @okely[1].] #box[Drie @okely[2].] #pad(x: 1cm)[Vier @okely[3].]",
    );

    for page in 1..=3 {
        pdf.assert_contains(&format!("(ibid., {page})"));
    }
}

#[test]
fn an_invisible_citation_leaves_no_trace_next_to_another() {
    let pdf = cite_with(
        "",
        ENTRIES,
        "(Smit in Moss 2011, 27)#cite(<moss>, form: none) @okely[9]. Twee @okely.",
    );

    pdf.assert_contains("(Smit in Moss 2011, 27) (Okely 1983, 9). Twee");
    pdf.assert_contains("Moss, Kim. 2011. Water.");
}

#[test]
fn the_source_of_a_quotation_comes_after_the_citations_inside_it() {
    let pdf = cite_with(
        "",
        ENTRIES,
        "#quote(attribution: <okely>)[Een @moss[1] a]. Twee @okely[2]. \
         #quote(attribution: <okely>)[Drie]. #quote(attribution: <moss>)[Vier @okely[4] b]. Vijf @moss.",
    );

    pdf.assert_contains("‘Een (Moss 2011, 1) a’ (Okely 1983). Twee (ibid., 2). ‘Drie’ (ibid.).");
    pdf.assert_contains("‘Vier (ibid., 4) b’ (Moss 2011). Vijf (ibid.).");
}

#[test]
fn after_a_layout_function_a_citation_is_complete() {
    let pdf = cite_with(
        "",
        ENTRIES,
        "Een @okely[5]. #layout(_ => [Twee @moss[6].]) Drie @okely[7].",
    );

    pdf.assert_contains("Drie (Okely 1983, 7).");
}

/// The text before the invisible citation names another source, so "ibid." would
/// be about that one.
#[test]
fn an_invisible_citation_of_the_same_work_breaks_the_chain_too() {
    let pdf = cite_with(
        "",
        ENTRIES,
        "(Smit in Moss 2011, 27)#cite(<moss>, form: none) Twee @moss[9]. Drie @moss.",
    );

    pdf.assert_contains("(Smit in Moss 2011, 27) Twee (Moss 2011, 9). Drie (ibid.).");
}
