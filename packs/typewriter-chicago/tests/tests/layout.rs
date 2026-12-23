//! Page layout of both variants (P1.3).

use typewriter_chicago_tests::{Line, Project, assert_close, render};

#[test]
fn the_title_is_alone_on_the_first_page() {
    let pdf = render("", "De tekst begint hier.");

    assert_eq!(pdf.line("Reizen en regels").page, 1);
    assert_eq!(pdf.line("De tekst begint hier.").page, 2);
}

/// The height of the letters in a line.
fn size(line: &Line) -> f64 {
    line.bottom - line.top
}

#[test]
fn the_title_is_larger_than_the_text() {
    let pdf = render("", "De tekst begint hier.");

    let title = size(pdf.line("Reizen en regels"));
    let text = size(pdf.line("De tekst begint hier."));
    assert!(title > text + 2.0, "title {title}, text {text}");
}

#[test]
fn the_title_is_bold() {
    let pdf = render("", "Tekst.");

    assert!(
        pdf.markup.contains("<b>Reizen en regels</b>"),
        "{}",
        pdf.markup
    );
}

#[test]
fn the_subtitle_is_smaller_than_the_title_but_larger_than_the_text() {
    let pdf = render("subtitle: [Een ondertitel]", "Tekst.");

    let title = size(pdf.line("Reizen en regels"));
    let subtitle = size(pdf.line("Een ondertitel"));
    let text = size(pdf.line("Tekst."));
    assert!(
        title > subtitle + 2.0 && subtitle > text + 2.0,
        "title {title}, subtitle {subtitle}, text {text}"
    );
}

#[test]
fn an_empty_subtitle_leaves_no_space() {
    let top = |arguments: &str| render(arguments, "Tekst.").line("Reizen en regels").top;

    let without = top("");

    for empty in ["\"\"", "[]"] {
        assert_close(top(&format!("subtitle: {empty}")), without);
    }
}

#[test]
fn the_title_page_shows_the_author() {
    let pdf = render("", "Tekst.");

    assert_eq!(pdf.line("Sam Voorbeeld").page, 1);
}

#[test]
fn the_title_page_shows_the_student_number() {
    let pdf = render(r#"student-number: "s0000000""#, "Tekst.");

    assert_eq!(pdf.line("Studentnummer: s0000000").page, 1);
}

#[test]
fn a_missing_student_number_leaves_out_its_line() {
    let pdf = render("", "Tekst.");

    assert!(!pdf.text().contains("Studentnummer"), "{}", pdf.text());
}

#[test]
fn an_empty_student_number_leaves_out_its_line() {
    for empty in ["\"\"", "[]"] {
        let pdf = render(&format!("student-number: {empty}"), "Tekst.");

        assert!(!pdf.text().contains("Studentnummer"), "{}", pdf.text());
    }
}

#[test]
fn the_text_uses_the_bundled_font_at_12_pt() {
    let pdf = render("", "Tekst van het essay.");

    let line = pdf.markup.lines().find(|line| line.contains("Tekst van"));
    let line = line.unwrap();
    assert!(line.contains(r#"font="12 TeXGyreTermes""#), "{line}");
}

/// Two paragraphs of several lines each, followed by a short one.
const PARAGRAPHS: &str = "#lorem(60)\n\n#lorem(60)\n\nSlot.";

#[test]
fn lines_are_20_7_pt_apart_also_between_paragraphs() {
    let pdf = render("", PARAGRAPHS);

    let lines = pdf.body(2);
    assert!(lines.len() > 8);
    for pair in lines.windows(2) {
        assert_close(pair[1].bottom - pair[0].bottom, 20.7);
    }
}

const CM: f64 = 72.0 / 2.54;

#[test]
fn pages_are_a4_with_margins_of_2_54_cm() {
    let pdf = render("", "#align(right)[Rechts]\n\n#lorem(900)");

    for (width, height) in &pdf.pages {
        assert_close(*width, 21.0 * CM);
        assert_close(*height, 29.7 * CM);
    }
    let lines = pdf.body(2);
    assert_close(lines[2].left, 72.0);
    assert_close(lines[0].right, 21.0 * CM - 72.0);
    // The first line of 12 pt starts at the margin; one more would not fit
    let first = lines[0];
    let last = lines.iter().rfind(|line| line.text.len() > 3).unwrap();
    let middle = |line: &Line| f64::midpoint(line.top, line.bottom);
    assert!((middle(first) - 78.0).abs() < 2.0, "{first:?}");
    let end = 29.7 * CM - 72.0;
    assert!(
        last.bottom < end + 1.0 && last.bottom > end - 21.0,
        "{last:?}"
    );
}

#[test]
fn pages_are_numbered_from_2_after_the_title_page() {
    let pdf = render("", "Een.\n#pagebreak()\nTwee.");

    let texts = |page| -> Vec<String> {
        let lines = pdf.page(page);
        lines.iter().map(|line| line.text.clone()).collect()
    };
    assert_eq!(
        texts(1),
        ["Reizen en regels", "Sam Voorbeeld", "Aantal woorden: 2"]
    );
    assert_eq!(texts(2), ["Een.", "2"]);
    assert_eq!(texts(3), ["Twee.", "3"]);
}

#[test]
fn the_text_is_justified_only_on_request() {
    let right_edges = |arguments| {
        let pdf = render(arguments, "#lorem(60)");
        let lines = pdf.page(2);
        [lines[0].right, lines[1].right, lines[2].right]
    };

    let ragged = right_edges("");
    assert!(ragged.iter().any(|right| *right < 520.0), "{ragged:?}");
    // Typst lets a comma or full stop hang slightly over the margin
    let justified = right_edges("justify: true");
    assert!(
        justified.iter().all(|right| (*right - 523.3).abs() < 3.0),
        "{justified:?}"
    );
}

#[test]
fn a_paragraph_after_another_is_indented() {
    let pdf = render("", PARAGRAPHS);

    assert_close(pdf.line("Slot.").left, 72.0 + 1.27 * CM);
}

#[test]
fn the_first_paragraph_after_a_heading_is_not_indented() {
    let pdf = render("", "Een.\n\nTwee.\n\n= Kop\n\nDrie.\n\nVier.");

    assert_close(pdf.line("Drie.").left, 72.0);
    assert_close(pdf.line("Vier.").left, 72.0 + 1.27 * CM);
}

#[test]
fn a_heading_has_the_size_of_the_text() {
    let pdf = render("", "= Een kop\n\nTekst.");

    assert_close(size(pdf.line("Een kop")), size(pdf.line("Tekst.")));
}

#[test]
fn a_blank_line_precedes_a_heading_and_none_follows() {
    let pdf = render("", "Voor.\n\n= Kop\n\nNa.");

    let [before, heading, after] = ["Voor.", "Kop", "Na."].map(|text| pdf.line(text).bottom);
    assert_close(after - before, 3.0 * 20.7);
    // The box of a bold letter is slightly different, so allow half a point
    assert!((heading - before - 2.0 * 20.7).abs() < 0.5);
}

#[test]
fn headings_are_bold_and_headings_of_subsections_italic() {
    let pdf = render("", "= Sectie\n\nEen.\n\n== Onderdeel\n\nTwee.");

    assert!(pdf.markup.contains("<b>Sectie</b>"), "{}", pdf.markup);
    assert!(pdf.markup.contains("<i>Onderdeel</i>"), "{}", pdf.markup);
}

#[test]
fn a_new_section_of_an_essay_continues_on_the_same_page() {
    let pdf = render("", "= Eerste\n\nEen.\n\n= Tweede\n\nTwee.");

    assert_eq!(pdf.line("Eerste").page, 2);
    assert_eq!(pdf.line("Tweede").page, 2);
}

#[test]
fn an_essay_has_no_contents_and_no_heading_numbers() {
    let pdf = render("", "= Eerste\n\nEen.");

    assert_eq!(pdf.pages.len(), 2);
    assert_eq!(pdf.body(2)[0].text, "Eerste");
}

const CHAPTERS: &str =
    "= Inleiding\n\nEen.\n\n== Aanleiding\n\nTwee.\n\n=== Detail\n\nDrie.\n\n= Methode\n\nVier.";

#[test]
fn chapters_and_sections_of_a_thesis_are_numbered() {
    let pdf = render("variant: \"thesis\"", CHAPTERS);

    let heading = |text| pdf.lines.iter().rfind(|line| line.text.ends_with(text));
    let texts = ["Methode", "Aanleiding", "Detail"].map(|text| heading(text).unwrap().text.clone());
    assert_eq!(texts, ["2 Methode", "1.1 Aanleiding", "Detail"]);
}

#[test]
fn section_headings_of_a_thesis_are_bold_and_subsections_italic() {
    let pdf = render("variant: \"thesis\"", CHAPTERS);

    assert!(pdf.markup.contains("Aanleiding</b>"), "{}", pdf.markup);
    assert!(pdf.markup.contains("<i>Detail</i>"), "{}", pdf.markup);
}

#[test]
fn a_thesis_has_a_table_of_contents_after_the_title_page() {
    let pdf = render("variant: \"thesis\"", CHAPTERS);

    let contents = pdf.body(2);
    assert_eq!(contents[0].text, "Inhoudsopgave");
    assert!(contents[1].text.starts_with("1 Inleiding"), "{contents:?}");
    assert!(contents[1].text.ends_with('3'), "{contents:?}");
}

#[test]
fn every_chapter_starts_on_a_new_page() {
    let pdf = render("variant: \"thesis\"", CHAPTERS);

    // Title page, contents and two chapters, without empty pages
    assert_eq!(pdf.pages.len(), 4);
    assert_eq!(pdf.body(3)[0].text, "1 Inleiding");
    assert_eq!(pdf.body(4)[0].text, "2 Methode");
}

#[test]
fn the_language_changes_the_words_of_the_template() {
    let pdf = render(
        "variant: \"thesis\", lang: \"en\", student-number: \"s0000000\"",
        CHAPTERS,
    );

    assert_eq!(pdf.body(2)[0].text, "Contents");
    assert_eq!(pdf.line("s0000000").text, "Student number: s0000000");
}

/// Typst repeats the layout at most five times. If that is not enough, it warns
/// and the result can be wrong; `render` fails on that warning. Texts of about
/// 38 pages with everything that needs more than one pass.
#[test]
fn a_long_thesis_has_a_stable_layout() {
    for seed in [29, 83, 219] {
        let body = format!(
            "#for chapter in range(6) [
               = Hoofdstuk
               #for i in range(24) [
                 #let number = (i + chapter * 26 + 1) * ({seed} * 7919 + i * 104729)
                 Alinea #lorem(20 + calc.rem(calc.rem(number, 9973), 90))
                 #if calc.rem(i, 3) == 0 [@anne[12-14]]
                 #if calc.rem(i, 9) == 4 [#footnote[#lorem(12) @martijn[3].]]
                 #if calc.rem(i, 7) == 3 [#quote[kort #quote[in] citaat] @moss @jansen]
                 #parbreak()
                 #if calc.rem(i, 11) == 5 [#quote(block: true)[#lorem(50) @moss]]
                 #if calc.rem(i, 13) == 6 [
                   #illustration(table(columns: 2)[a][b][c][d], title: [Tabel], source: [@moss])
                 ]
               ]
             ]
             #bibliography(read(\"references.bib\", encoding: none))"
        );
        let pdf = Project::new()
            .file(
                "references.bib",
                "@book{anne, author = {de Koning, Anne}, date = {2013}, title = {Dorpen}}
                 @book{martijn, author = {de Koning, Martijn}, date = {2012}, title = {Steden}}
                 @book{moss, author = {Moss, Kim}, date = {2011}, title = {Water}}
                 @book{jansen, author = {Jansen, Kim}, date = {2010}, title = {Vuur}}",
            )
            .render("variant: \"thesis\"", &body);

        assert!(pdf.pages.len() >= 30, "{} pages", pdf.pages.len());
    }
}

#[test]
fn a_heading_without_a_number_starts_at_the_margin() {
    let pdf = render("variant: \"thesis\"", "= Een\n== Twee\n=== Drie\nTekst.");

    let drie = pdf
        .body(3)
        .into_iter()
        .find(|line| line.text == "Drie")
        .unwrap();
    assert_close(drie.left, 72.0);
}

#[test]
fn the_text_prefers_times_new_roman_and_then_its_free_equivalents() {
    render(
        "",
        "#context assert.eq(
           text.font,
           (\"times new roman\", \"tex gyre termes\", \"liberation serif\"),
         )",
    );
}

#[test]
fn a_thesis_has_no_empty_pages_between_contents_and_chapters() {
    let pdf = render(
        "variant: \"thesis\"",
        "#pagebreak()\n= Een\nTekst.\n#pagebreak()\n= Twee\nTekst.",
    );

    let starts: Vec<_> = (2..=pdf.pages.len())
        .map(|page| pdf.body(page)[0].text.clone())
        .collect();
    assert_eq!(starts, ["Inhoudsopgave", "1 Een", "2 Twee"]);
}

/// Only the first paragraph of a section starts at the margin.
#[test]
fn a_paragraph_after_a_quotation_or_illustration_is_indented() {
    let blocks = [
        "#quote(block: true)[Citaat]",
        "#illustration(table[a], title: [T], source: [Zelf]) <a>",
        "#figure(rect[a], caption: [T])",
        "#illustration(kind: \"box\", title: [T])[Tekst]",
        "- Punt",
        "+ Punt",
        "$ a + b $",
        "#table[a]",
        "#rect[a]",
        "#align(center, table[a])",
        "#grid[a]",
        "#block[a]",
        "#image(bytes(\"<svg xmlns='http://www.w3.org/2000/svg' width='9' height='9'/>\"))",
    ];
    let starts = [
        "Nieuw",
        "_Nieuw_",
        "#text(fill: blue)[Nieuw]",
        "#quote[Nieuw]",
    ];
    for (number, block) in blocks.iter().enumerate() {
        let start = starts[number % starts.len()];
        let body = format!(
            "Een.\n\n{block}\n\n{start} begin.\n\nVolgende.\n\n{block}\n\n= Kop\n\nEerste.\n\n\
             #set text(fill: red)\n{block}\n\n// Opmerking\n{start} einde."
        );
        let pdf = render("", &body);

        for (text, indent) in [
            ("begin.", 1.27),
            ("Volgende.", 1.27),
            ("Eerste.", 0.0),
            ("einde.", 1.27),
        ] {
            let line = pdf
                .lines
                .iter()
                .find(|line| line.text.ends_with(text))
                .unwrap();
            assert_close(line.left, 72.0 + indent * CM);
        }
    }
}

#[test]
fn text_directly_after_a_quotation_continues_the_paragraph() {
    let pdf = render(
        "",
        "Een.\n\n#quote(block: true)[Citaat]\nVerder.\n\nNieuw.\n\n\
         #illustration(rect[a], title: [T]) <a>\nOok verder.",
    );

    assert_close(pdf.line("Verder.").left, 72.0);
    assert_close(pdf.line("Nieuw.").left, 72.0 + 1.27 * CM);
    assert_close(pdf.line("Ook verder.").left, 72.0);
}

#[test]
fn after_a_quotation_another_indent_of_the_writer_is_kept() {
    let pdf = render(
        "",
        "#set par(first-line-indent: 2cm)\n#quote(block: true)[Citaat]\n\nNieuw.\n\nVolgende.",
    );

    assert_close(pdf.line("Nieuw.").left, 72.0 + 2.0 * CM);
    assert_close(pdf.line("Volgende.").left, 72.0 + 2.0 * CM);
}

#[test]
fn blocks_after_each_other_have_no_empty_paragraph_between_them() {
    let distance = |between: &str| {
        let quotation = "#quote(block: true)[Citaat]";
        let pdf = render(
            "",
            &format!("{quotation}{between}#quote(block: true)[Slot]"),
        );
        pdf.line("Slot").top - pdf.line("Citaat").top
    };

    assert_close(distance("\n\n"), distance("\n"));
    assert_close(distance("\n\n#metadata(1)\n\n"), distance("\n"));
}

#[test]
fn the_indents_keep_labels_and_accept_a_setting_without_text_after_it() {
    let pdf = render(
        "",
        "#show <groep>: it => [#it (groep)]\n#quote(block: true)[Citaat]\n\n\
         #[Woorden in #emph[een] zin.] <groep>\n#set text(fill: red)",
    );

    assert_close(pdf.line("Woorden").left, 72.0 + 1.27 * CM);
    pdf.assert_contains("Woorden in een zin. (groep)");
}

#[test]
fn extra_space_after_a_quotation_keeps_the_indent() {
    let pdf = render(
        "",
        "#quote(block: true)[Citaat]\n\n#v(1cm)\n\nNieuw.\n\n#v(1cm)\n\nVolgende.",
    );

    assert_close(pdf.line("Nieuw.").left, 72.0 + 1.27 * CM);
    assert_close(pdf.line("Volgende.").left, 72.0 + 1.27 * CM);
}
