//! The number of words on the title page (P1.3).

use typewriter_chicago_tests::{Pdf, Project, cite_with, render};

/// The number of words on the title page of a Dutch document.
#[track_caller]
fn count(pdf: &Pdf) -> usize {
    let line = pdf
        .lines
        .iter()
        .find_map(|line| line.text.strip_prefix("Aantal woorden: "));
    line.expect("no word count").parse().unwrap()
}

#[test]
fn the_title_page_shows_the_number_of_words() {
    let pdf = render("", "Vijf woorden in deze zin.");

    assert_eq!(count(&pdf), 5);
    assert_eq!(pdf.line("Aantal woorden: 5").page, 1);
    render("lang: \"en\"", "Two words.").assert_contains("Word count: 2");
}

#[test]
fn a_count_from_the_editor_replaces_that_of_the_template() {
    let project = Project::new().file(
        "main.typ",
        "#import \"@local/typewriter-chicago:1.0.0\": *
         #show: chicago.with(title: [Titel], author: [Sam Voorbeeld])
         Drie korte woorden.",
    );

    project.typst(&["compile", "--input", "wordcount=1234", "main.typ"]);

    assert_eq!(count(&Pdf::read(&project.path().join("main.pdf"))), 1234);
}

/// Each part has a length of its own, so the total shows which parts count.
#[test]
fn headings_and_footnotes_count_but_illustrations_and_citations_do_not() {
    let body = "= Kop een
        Tekst van vier #strong[woor]den.#footnote[Noot @moss[p. 5 en verder] #lorem(14)]
        Ook @moss[p. 5 en verder] en #quote[\"los\" – woord] en Jan's boek.

        #illustration(table[Cel met #lorem(100)], title: [Titel #lorem(200)], source: [Telling @moss])
        #illustration(rect[Kaart #lorem(400)], title: [Titel])

        - Punt een
        - Punt twee

        $ a + b $
        #bibliography(read(\"references.bib\", encoding: none))";
    let pdf = Project::new()
        .file(
            "references.bib",
            "@book{moss, author = {Moss, Kim}, date = {2011}, title = {Water en vuur}}",
        )
        .render("variant: \"thesis\"", body);

    // Heading 2, text 4, footnote 15, sentence 7, list 4
    assert_eq!(count(&pdf), 2 + 4 + 15 + 7 + 4);
}

#[test]
fn words_in_a_grid_do_not_count() {
    let pdf = render(
        "",
        "Twee woorden. #grid(columns: 2)[Links in een raster][Rechts]",
    );

    assert_eq!(count(&pdf), 2);
}

#[test]
fn the_words_in_a_box_count_but_not_its_title_and_source_line() {
    let body = "Twee woorden.
        #illustration(kind: \"box\", title: [Titel van drie], source: [Eigen werk van mij])[
          Vier #strong[woor]den in kader.#footnote[Noot erbij.] #table[Cel met tekst]
        ]
        #illustration(kind: \"box\")[Nog drie woorden]";

    assert_eq!(count(&render("", body)), 2 + 4 + 2 + 3);
}

#[test]
fn markup_inside_a_word_does_not_split_it() {
    let markup = [
        "strong",
        "emph",
        "underline",
        "overline",
        "strike",
        "highlight",
        "smallcaps",
        "text(red)",
        "link(\"https://example.org\")",
    ];
    for function in markup {
        let pdf = render("", &format!("Twee #{function}[woor]den."));

        assert_eq!(count(&pdf), 2, "{function}");
    }
}

#[test]
fn a_raised_or_lowered_part_does_not_split_a_word() {
    for (text, words) in [("In de 19#super[e] eeuw.", 4), ("Men dronk H#sub[2]O.", 3)] {
        assert_eq!(count(&render("", text)), words, "{text}");
    }
}

#[test]
fn a_box_in_the_line_does_not_split_a_word() {
    assert_eq!(count(&render("", "Zie #box[oud]e huis.")), 3);
}

/// Such boxes stand next to each other as columns.
#[test]
fn boxes_with_a_width_are_not_part_of_one_word() {
    let columns = "#box(width: 40%)[Links]#box(width: 40%)[Rechts]";

    assert_eq!(count(&render("", columns)), 2);
}

#[test]
fn a_term_is_not_part_of_the_first_word_of_its_description() {
    assert_eq!(count(&render("", "/ Etnografie: beschrijving")), 2);
}

#[test]
fn the_source_of_a_quotation_does_not_count() {
    let sources = ["[Jan Smit]", "[Jan Smit, in @moss[p. 5]]", "<moss>"];
    let quotations = ["block: true", "block: false"];

    let counts = quotations.map(|form| {
        sources.map(|source| {
            let quotation = format!("#quote({form}, attribution: {source})[Een lang citaat] hier.");
            count(&cite_with(
                "",
                "@book{moss, author = {Moss, Kim}, date = {2011}, title = {Water en vuur}}",
                &quotation,
            ))
        })
    });

    assert_eq!(counts, [[4; 3]; 2]);
}

#[test]
fn the_parts_of_a_stack_are_not_one_word() {
    assert_eq!(count(&render("", "#stack(dir: ltr)[Links][Rechts]")), 2);
}

#[test]
fn the_word_for_a_heading_in_references_does_not_count() {
    let heading = "#heading(supplement: [Bijlage A])[Vragen]";

    assert_eq!(count(&render("", heading)), 1);
}

#[test]
fn a_number_counts_as_a_word() {
    assert_eq!(count(&render("", "In 2016 kwam")), 3);
}

#[test]
fn a_table_of_contents_with_a_title_of_the_writer_does_not_count() {
    let body = "Twee woorden. #outline(title: [Mijn eigen inhoud])";

    assert_eq!(count(&render("", body)), 2);
}
