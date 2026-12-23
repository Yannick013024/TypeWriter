//! The order and layout of the bibliography, and the 3-em dash (P1.3).

use typewriter_chicago_tests::samples::{KELLY, KONING, OKELY};
use typewriter_chicago_tests::{assert_close, cite, cite_with, cite_yaml};

#[test]
fn the_bibliography_ignores_a_surname_prefix_when_sorting() {
    let pdf = cite(KONING, "@moss @anne @martijn @jansen");

    assert_eq!(
        pdf.entries(),
        [
            "Jansen, Kim. 2010. Vuur.",
            "Koning, Anne de. 2013. Dorpen.",
            "Koning, Martijn de. 2012. Steden.",
            "Moss, Kim. 2011. Water.",
        ]
    );
}

const JENKINS: &str = "@book{both, author = {Jenkins, Richard and Abel, Kim}, date = {1990},
  title = {Together}}
@book{social, author = {Jenkins, Richard}, date = {2004}, title = {Social Identity}}
@book{ethnicity, author = {Jenkins, Richard}, date = {1997}, title = {Rethinking Ethnicity}}
@book{again, author = {Jenkins, Richard and Abel, Kim}, date = {1995}, title = {Again}}";

#[test]
fn a_repeated_author_becomes_a_long_dash() {
    let pdf = cite(JENKINS, "@both @social @ethnicity @again");

    assert_eq!(
        pdf.entries(),
        [
            "Jenkins, Richard. 1997. Rethinking Ethnicity.",
            "———. 2004. Social Identity.",
            "Jenkins, Richard, and Kim Abel. 1990. Together.",
            "———. 1995. Again.",
        ]
    );
}

const GROUPS: &str = "@book{a, author = {Aa, K. and Bb, A. and Cc, K.}, date = {2001}, title = {A}}
@book{b, author = {Aa, K. and Bb, A. and Cc, K.}, date = {2002}, title = {B}}
@book{c, author = {Aa, K. and Dd, A. and Ee, K.}, date = {2000}, title = {C}}
@book{d, author = {Aa, K. and Ab, Z.}, date = {2003}, title = {D}}
@book{e, translator = {Zz, K.}, date = {2001}, title = {E}}
@book{f, translator = {Zz, K.}, date = {2002}, title = {F}}";

#[test]
fn groups_of_authors_are_sorted_by_surname_in_both_languages() {
    let titles = |arguments| {
        let pdf = cite_with(arguments, GROUPS, "@a @b @c @d @e @f");
        let text = pdf
            .body(2)
            .iter()
            .map(|line| line.text.as_str())
            .collect::<Vec<_>>();
        text.iter()
            .filter_map(|line| line.split(". 200").nth(1))
            .map(|rest| rest[3..4].to_string())
            .collect::<String>()
    };

    assert_eq!(titles("lang: \"en\""), "DABCEF");
    assert_eq!(titles(""), "DABCEF");
}

#[test]
fn a_repeated_group_or_translator_becomes_one_dash() {
    let pdf = cite_with("", GROUPS, "@a @b @e @f");

    pdf.assert_contains("Aa, K., A. Bb, en K. Cc. 2001. A. ———. 2002. B.");
    pdf.assert_contains("Zz, K., vert. 2001. E. ———, vert. 2002. F.");
}

#[test]
fn entries_have_a_hanging_indent_and_the_line_distance_of_the_text() {
    let pdf = cite(KELLY, "@kelly");

    let lines = pdf.body(2);
    let first = lines
        .iter()
        .position(|line| line.text.starts_with("Kelly, John"))
        .unwrap();
    assert_close(lines[first].left, 72.0);
    for later in &lines[first + 1..] {
        assert!(later.left > 72.0 + 12.0, "no hanging indent: {later:?}");
    }
    // Italics have a slightly different height
    let distance = lines[first + 1].bottom - lines[first].bottom;
    assert!((distance - 20.7).abs() < 0.5, "{distance} pt between lines");
}

#[test]
fn repeated_editors_and_translators_become_one_dash() {
    let entry = |key: &str, role: &str, names: &str, year: u32| {
        format!("@book{{{key}, {role} = {{{names}}}, date = {{{year}}}, title = {{T{key}}}}}\n")
    };
    let two = "Aa, Piet and Bb, Klaas";
    let three = "Cc, Piet and Dd, Klaas and Ee, Kim";
    let four = "Ff, Piet and Gg, Klaas";
    let file = entry("a", "editor", two, 1990)
        + &entry("b", "editor", two, 1995)
        + &entry("c", "editor", three, 1990)
        + &entry("d", "editor", three, 1995)
        + &entry("e", "translator", four, 1990)
        + &entry("f", "translator", four, 1995);

    let dutch = cite_with("", &file, "@a, @b, @c, @d, @e, @f");
    dutch.assert_contains("Aa, Piet, en Klaas Bb, red. 1990. Ta. ———, red. 1995. Tb.");
    dutch.assert_contains("en Kim Ee, red. 1990. Tc. ———, red. 1995. Td.");
    dutch.assert_contains("en Klaas Gg, vert. 1990. Te. ———, vert. 1995. Tf.");
    let english = cite(&file, "@a, @b, @c, @d, @e, @f");
    english.assert_contains("Aa, Piet, and Klaas Bb, eds. 1990. Ta. ———, eds. 1995. Tb.");
    english.assert_contains("and Kim Ee, eds. 1990. Tc. ———, eds. 1995. Td.");
    english.assert_contains("and Klaas Gg, trans. 1990. Te. ———, trans. 1995. Tf.");
}

#[test]
fn a_surname_prefix_with_a_capital_or_apostrophe_is_ignored_when_sorting() {
    let names = [
        "van 't Hof, Jan",
        "De Boeck, Filip",
        "Van Maanen, John",
        "'t Hart, Maarten",
        "in 't Veld, Roel",
        "Le Guin, Ursula",
        "Van der Geest, Sjaak",
        "{Van den} {Berg}, Jan",
        "van de {C}asteele, Jan",
        "Van, Kim",
        "Ursula de la Vega Ruiz",
        "{De Wereld}",
        "Adams, A.",
        "Hall, B.",
        "Hoek, C.",
        "Zeeman, D.",
    ];
    let mut file = String::new();
    let mut body = String::new();
    for (index, name) in names.iter().enumerate() {
        file +=
            &format!("@book{{k{index}, author = {{{name}}}, title = {{T}}, date = {{2001}}}}\n");
        body += &format!("@k{index}, ");
    }

    let pdf = cite(&file, &body);

    // Typst puts the prefix after the first name
    let expected = [
        "Adams, A.",
        "Berg, Jan Van den",
        "Boeck, Filip De",
        "Casteele, Jan van de",
        "Geest, Sjaak Van der",
        "Guin, Ursula Le",
        "Hall, B.",
        "Hart, Maarten ’t",
        "Hoek, C.",
        "Hof, Jan van ’t",
        "Maanen, John Van",
        "Van, Kim",
        "Vega Ruiz, Ursula de la",
        "Veld, Roel in ’t",
        "De Wereld.",
        "Zeeman, D.",
    ];
    let entries = pdf.entries();
    assert_eq!(entries.len(), expected.len(), "{entries:#?}");
    for (entry, name) in entries.iter().zip(expected) {
        assert!(entry.starts_with(name), "{name} in {entries:#?}");
    }
}

#[test]
fn a_work_without_people_has_the_place_of_the_name_that_is_printed() {
    // Typst ignores the fields that don't belong to the kind of entry
    let file =
        "@misc{title, title = {Molens}, booktitle = {Aa}, journaltitle = {Bb}, date = {2001}}
      @article{special, title = {Cc}, journaltitle = {Etnofoor}, issuetitle = {Nieuwe Molens},
        institution = {Aa}, date = {2001}}
      @article{issue, title = {Dd}, journaltitle = {Molens}, organization = {Aa}, date = {2001}}
      @report{report, title = {Aa}, institution = {Raad}, publisher = {Aa}, date = {2001}}
      @online{site, title = {Aa}, organization = {Raad}, institution = {Aa}, date = {2001}}";

    let pdf = cite(file, "@title, @special, @issue, @report, @site");

    pdf.assert_contains("(“Molens” 2001b), (Nieuwe Molens 2001), (Molens 2001a), (Raad 2001a),");
    let names: Vec<_> = pdf
        .entries()
        .iter()
        .map(|entry| entry.split(" 2001").next().unwrap().to_string())
        .collect();
    assert_eq!(
        names,
        ["Molens.", "“Molens.”", "Nieuwe Molens.", "Raad.", "———."]
    );
}

#[test]
fn an_article_does_not_count_when_sorting_newspapers_organisations_and_titles() {
    let file = "@article{a, title = {Tt}, journaltitle = {The Guardian}, date = {2001}}
      @book{b, author = {{De Hoge Raad}}, title = {Tt}, date = {2001}}
      @article{c, title = {Tt}, journaltitle = {Forum}, date = {2001}}
      @book{d, author = {Moss, Kim}, title = {The Aim}, date = {2001}}
      @book{e, author = {Moss, Kim}, title = {Boats}, date = {2001}}
      @book{f, author = {Moss, Kim}, title = {``An Account''}, date = {2001}}";

    let pdf = cite(file, "@a, @b, @c, @d, @e, @f");

    pdf.assert_contains("(Moss 2001b), (Moss 2001c), (Moss 2001a)");
    let starts: Vec<_> = pdf
        .entries()
        .iter()
        .map(|entry| entry[..6].to_string())
        .collect();
    assert_eq!(starts[..4], ["Forum.", "The Gu", "De Hog", "Moss, "]);
}

#[test]
fn a_full_citation_in_the_text_has_no_dash() {
    let pdf = cite(
        OKELY,
        "@market #footnote[#cite(<gypsies>, form: \"full\")] #cite(<later>, form: \"full\")",
    );

    pdf.assert_contains("Okely, Judith. 1983a. Gypsies.");
    pdf.assert_contains("Okely, Judith. 1996. Culture.");
    assert_eq!(pdf.text().matches("———").count(), 2, "{}", pdf.text());
}

#[test]
fn an_organisation_is_sorted_by_all_of_its_name() {
    let file = "@book{a, author = {{Van Dale Uitgevers}}, title = {Tt}, date = {2001}}
      @book{b, author = {Moss, Kim}, title = {Tt}, date = {2001}}
      @book{c, author = {Zee, Els}, title = {Tt}, date = {2001}}";

    let pdf = cite(file, "@a @b @c");

    let expected = [
        "Moss, Kim. 2001. Tt.",
        "Van Dale Uitgevers. 2001. Tt.",
        "Zee, Els. 2001. Tt.",
    ];
    assert_eq!(pdf.entries(), expected);
}

/// With capitals, the whole prefix is part of the surname until the template
/// recognises it.
#[test]
fn a_prefix_of_several_words_is_ignored_when_sorting() {
    let prefixes = [
        "Auf Der",
        "De La",
        "De Las",
        "De Los",
        "Op De",
        "Und Der",
        "Van De",
        "Van Den",
        "Van Der",
        "Van Het",
        "Von Den",
        "Von Der",
        "Von Und Zu",
    ];
    // The surnames are Mb, Mc and so on, between Ma and Mz
    let mut file = String::from(
        "@book{first, author = {Ma, Kim}, title = {T}, date = {2001}}
         @book{last, author = {Mz, Kim}, title = {T}, date = {2001}}\n",
    );
    let mut body = String::from("@last @first ");
    let mut expected = vec!["Ma".to_owned()];
    for (letter, prefix) in ('b'..).zip(prefixes) {
        file += &format!(
            "@book{{{letter}, author = {{{prefix} M{letter}, Kim}}, title = {{T}}, date = {{2001}}}}\n"
        );
        body += &format!("@{letter} ");
        expected.push(format!("M{letter}"));
    }
    expected.push("Mz".to_owned());

    let pdf = cite(&file, &body);

    let surnames: Vec<_> = pdf
        .entries()
        .iter()
        .map(|entry| entry.split(',').next().unwrap().to_owned())
        .collect();
    assert_eq!(surnames, expected);
}

#[test]
fn a_prefix_with_a_curly_apostrophe_is_ignored_when_sorting() {
    let file = "@book{a, author = {Adams, A.}, title = {Een}, date = {2001}}
      @book{hart, author = {’t Hart, Maarten}, title = {Twee}, date = {2001}}
      @book{moss, author = {Moss, Kim}, title = {Drie}, date = {2001}}";

    let pdf = cite(file, "@moss @hart @a");

    let entries = pdf.entries();
    for (entry, title) in entries.iter().zip(["Een.", "Twee.", "Drie."]) {
        assert!(entry.ends_with(title), "{entries:#?}");
    }
}

#[test]
fn a_preposition_with_a_capital_before_t_is_part_of_the_prefix() {
    let file = "@book{a, author = {Adams, A.}, title = {T}, date = {2001}}
      @book{hof, author = {Van 't Hof, Kim}, title = {T}, date = {2001}}
      @book{moss, author = {Moss, Kim}, title = {T}, date = {2001}}
      @book{veld, author = {In 't Veld, Roel}, title = {T}, date = {2001}}
      @book{zeeman, author = {Zeeman, D.}, title = {T}, date = {2001}}";

    let pdf = cite(file, "@zeeman @veld @moss @hof @a");

    let expected = [
        "Adams, A. 2001. T.",
        "Hof, Kim Van ’t. 2001. T.",
        "Moss, Kim. 2001. T.",
        "Veld, Roel In ’t. 2001. T.",
        "Zeeman, D. 2001. T.",
    ];
    assert_eq!(pdf.entries(), expected);
}

/// Word processors and reference managers type these marks.
#[test]
fn a_prefix_with_a_curly_mark_is_printed_after_the_first_name() {
    let file = "@book{a, author = {’t Aa, Kim}, title = {T}, date = {2001}}
      @book{b, author = {‘t Bb, Kim}, title = {T}, date = {2001}}
      @book{c, author = {van ’t Cc, Kim}, title = {T}, date = {2001}}
      @book{d, author = {Van ‘t Dd, Kim}, title = {T}, date = {2001}}";

    let pdf = cite(file, "@a @b @c @d");

    let expected = [
        "Aa, Kim ’t. 2001. T.",
        "Bb, Kim ‘t. 2001. T.",
        "Cc, Kim van ’t. 2001. T.",
        "Dd, Kim Van ‘t. 2001. T.",
    ];
    assert_eq!(pdf.entries(), expected);
}

/// Reference managers put such braces around a surname.
#[test]
fn a_prefix_inside_the_braces_of_a_surname_is_ignored_when_sorting() {
    let file = "@book{a, author = {{Van 't Aa}, Kim}, title = {T}, date = {2001}}
      @book{b, author = {{van 't Bb Smit}, Kim}, title = {T}, date = {2001}}";

    let pdf = cite(file, "@a @b");

    let expected = ["Aa, Kim Van ’t. 2001. T.", "Bb Smit, Kim van ’t. 2001. T."];
    assert_eq!(pdf.entries(), expected);
}

#[test]
fn a_prefix_with_t_in_a_yaml_file_is_ignored_when_sorting() {
    let file = "a: { type: book, title: T, date: 2001, author: \"Van 't Aa, Kim\" }
b: { type: book, title: T, date: 2001, author: ['’t Bb, Jr., Kim', \"In 't Veld, Roel\"] }
c: { type: book, title: T, date: 2001, affiliated: { role: translator, names: \"Op 't Cc, Kim\" } }
d: { type: chapter, title: T, date: 2001, parent: { title: B, editor: \"Van 't Dd, Kim\" } }";

    let pdf = cite_yaml(file, "@a @b @c @d");

    let entries = pdf.entries();
    let expected = [
        "Aa, Kim Van ’t. 2001.",
        "Bb, Kim ’t, Jr., and Roel In ’t Veld. 2001.",
        "Cc, Kim Op ’t, trans. 2001.",
        "Dd, Kim Van ’t, ed. 2001.",
    ];
    assert_eq!(entries.len(), expected.len(), "{entries:#?}");
    for (entry, names) in entries.iter().zip(expected) {
        assert!(entry.starts_with(names), "{names} in {entries:#?}");
    }
}

#[test]
fn a_name_with_van_t_has_one_place_with_a_dash_letters_and_initials() {
    let file = "@book{a, author = {Van 't Hof, Kim}, title = {Aa}, date = {2001}}
      @book{b, author = {{Van 't} Hof, Kim}, title = {Bb}, date = {2001}}
      @book{c, author = {Kok, An and Van 't Hof, Li}, title = {Cc}, date = {2001}}
      @book{d, author = {van 't Hof, Jan}, title = {In 't Veld, een studie}, date = {2001}}";

    let pdf = cite(file, "@b, @a, @c, @d");

    pdf.assert_contains(
        "(K. Van ’t Hof 2001b), (K. Van ’t Hof 2001a), (Kok and L. Van ’t Hof 2001), (J. van ’t Hof 2001)",
    );
    let expected = [
        "Hof, Jan van ’t. 2001. In ’t Veld, een studie.",
        "Hof, Kim Van ’t. 2001a. Aa.",
        "———. 2001b. Bb.",
        "Kok, An, and Li Van ’t Hof. 2001. Cc.",
    ];
    assert_eq!(pdf.entries(), expected);
}

#[test]
fn a_prefix_with_a_tie_before_t_is_ignored_when_sorting() {
    let file = "@book{hof, author = {Van~'t Hof, Kim}, title = {T}, date = {2001}}
      @book{moss, author = {Moss, Kim}, title = {T}, date = {2001}}";

    let pdf = cite(file, "@moss @hof");

    let expected = ["Hof, Kim Van ’t. 2001. T.", "Moss, Kim. 2001. T."];
    assert_eq!(pdf.entries(), expected);
}

#[test]
fn a_work_in_a_yaml_file_can_have_the_key_author() {
    for key in ["author", "editor", "names"] {
        let file =
            format!("{key}: {{ type: book, title: T, date: 2001, author: \"Van 't Hof, Kim\" }}");

        let pdf = cite_yaml(&file, &format!("@{key}"));

        assert_eq!(pdf.entries(), ["Hof, Kim Van ’t. 2001. T."], "{key}");
    }
}

#[test]
fn a_prefix_with_t_of_a_second_author_is_ignored_when_sorting() {
    let file = "@book{moss, author = {Kok, An and Moss, Kim}, title = {T}, date = {2001}}
      @book{aa, author = {Kok, An and Van 't Aa, Li}, title = {T}, date = {2001}}";

    let pdf = cite(file, "@moss @aa");

    let expected = [
        "Kok, An, and Li Van ’t Aa. 2001. T.",
        "Kok, An, and Kim Moss. 2001. T.",
    ];
    assert_eq!(pdf.entries(), expected);
}

#[test]
fn an_organisation_with_van_t_in_a_yaml_file_keeps_its_name() {
    let file = "{ moss: { type: book, title: T, date: 2001, author: 'Moss, Kim' },
      hoff: { type: book, title: T, date: 2001, author: \"Van 't Hoff Instituut\" } }";

    let pdf = cite_yaml(file, "@hoff @moss");

    let expected = ["Moss, Kim. 2001. T.", "Van ’t Hoff Instituut. 2001. T."];
    assert_eq!(pdf.entries(), expected);
}

#[test]
fn every_preposition_before_t_is_ignored_when_sorting() {
    let prepositions = [
        "Aan", "Bij", "In", "Onder", "Op", "Over", "Uit", "Van", "Voor",
    ];
    // The surnames are Mb, Mc and so on, between Ma and Mz
    let mut file = String::from(
        "@book{first, author = {Ma, Kim}, title = {T}, date = {2001}}
         @book{last, author = {Mz, Kim}, title = {T}, date = {2001}}\n",
    );
    let mut body = String::from("@last @first ");
    let mut expected = vec!["Ma, Kim. 2001. T.".to_owned()];
    for (letter, preposition) in ('b'..).zip(prepositions) {
        file += &format!(
            "@book{{{letter}, author = {{{preposition} 't M{letter}, Kim}}, title = {{T}}, date = {{2001}}}}\n"
        );
        body += &format!("@{letter} ");
        expected.push(format!("M{letter}, Kim {preposition} ’t. 2001. T."));
    }
    expected.push("Mz, Kim. 2001. T.".to_owned());

    assert_eq!(cite(&file, &body).entries(), expected);
}

/// Typst prints the prefix first here, so this only looks at the order.
#[test]
fn a_prefix_from_the_list_can_have_a_curly_apostrophe() {
    let file = "@book{moss, author = {Moss, Kim}, title = {Een}, date = {2001}}
      @book{oro, author = {Dell’ Oro, Jan}, title = {Twee}, date = {2001}}
      @book{pot, author = {Pot, Li}, title = {Drie}, date = {2001}}";

    let pdf = cite(file, "@pot @oro @moss");

    let entries = pdf.entries();
    assert_eq!(entries.len(), 3, "{entries:#?}");
    for (entry, title) in entries.iter().zip(["Een.", "Twee.", "Drie."]) {
        assert!(entry.ends_with(title), "{entries:#?}");
    }
}
