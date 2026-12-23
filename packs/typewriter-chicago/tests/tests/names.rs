//! Names in citations: several authors, prefixes and initials (P1.3).

use typewriter_chicago_tests::samples::KONING;
use typewriter_chicago_tests::{Project, cite, cite_with, cite_yaml};

const WARD: &str = "@book{ward,
  author = {Ward, Geoffrey C. and Burns, Ken}, date = {2007},
  title = {The War: An Intimate History, 1941--1945},
  publisher = {Knopf}, location = {New York},
}";

#[test]
fn two_authors() {
    let pdf = cite(WARD, "@ward[52]");

    pdf.assert_contains("(Ward and Burns 2007, 52)");
    pdf.assert_contains("Ward, Geoffrey C., and Ken Burns. 2007. The War");
}

#[test]
fn two_authors_in_dutch() {
    let pdf = cite_with("", WARD, "@ward[52]");

    pdf.assert_contains("(Ward en Burns 2007, 52)");
    pdf.assert_contains("Ward, Geoffrey C., en Ken Burns. 2007.");
}

const BARNES: &str = "@book{barnes,
  author = {Barnes, Dana and Cole, Eli and Dunn, Fay and Eden, Gus}, date = {2010},
  title = {Plastics}, publisher = {Sage}, location = {London},
}
@book{three,
  author = {Barnes, Dana and Cole, Eli and Dunn, Fay}, date = {2011},
  title = {Metals}, publisher = {Sage}, location = {London},
}";

#[test]
fn four_authors_are_shortened_in_the_text_only() {
    let pdf = cite(BARNES, "@barnes[4] and @three");

    pdf.assert_contains("(Barnes et al. 2010, 4) and (Barnes, Cole, and Dunn 2011)");
    pdf.assert_contains("Barnes, Dana, Eli Cole, Fay Dunn, and Gus Eden. 2010. Plastics");
}

#[test]
fn et_al_is_the_same_in_dutch() {
    cite_with("", BARNES, "@barnes[4]").assert_contains("(Barnes et al. 2010, 4)");
}

#[test]
fn a_surname_prefix_is_part_of_the_name() {
    let pdf = cite(KONING, "@anne[3]");

    pdf.assert_contains("(De Koning 2013, 3)");
}

#[test]
fn authors_with_the_same_surname_get_initials() {
    let pdf = cite(KONING, "@anne @martijn @moss");

    pdf.assert_contains("(A. de Koning 2013; M. de Koning 2012; Moss 2011)");
}

#[test]
fn initials_only_for_different_people_that_are_named() {
    let entries = "@book{a, author = {Kim de Koning}, date = {2001}, title = {A}}
      @book{b, author = \"de Koning, K.\", date = 2002, title = {B}}
      @book{c, author = {Lans, Dana and Cole, Eli and Dunn, Fay and de Koning, Anne},
        date = {2003}, title = {C}}
      @book{d, author = {de Koning, Zoe}, date = {2004}, title = {D}}
      @book{e, editor = {Lans, Pim}, date = {2005}, title = {{E}} }";

    // The same person twice, a hidden fourth author and a work that is not cited
    cite(entries, "@a @b @c").assert_contains("(De Koning 2001; De Koning 2002; Lans et al. 2003)");
    cite(entries, "@a @c @d @e").assert_contains(
        "(K. de Koning 2001; D. Lans et al. 2003; Z. de Koning 2004; P. Lans 2005)",
    );
}

#[test]
fn a_yaml_file_gets_initials_too() {
    let pdf = cite_yaml(
        "anne: { type: book, title: A, author: 'de Koning, Anne', date: 2013 }
martijn: { type: book, title: B, date: 2012,
  author: [{ name: Koning, prefix: de, given-name: Martijn }, 'Moss, Kim'] }
moss: { type: book, title: C, editor: 'Moss, Dana', date: 2011 }",
        "@anne @martijn @moss",
    );

    pdf.assert_contains("(A. de Koning 2013; M. de Koning and K. Moss 2012; D. Moss 2011)");
}

#[test]
fn a_name_with_an_accent_in_tex_gets_initials() {
    let pdf = cite(
        "@book{anna, author = {M{\\\"u}ller, Anna}, date = {2001}, title = {A}}
         @book{bert, author = {M\\\"{u}ller, Bert}, date = {2002}, title = {B}}
         @book{cas, author = {Müller, Cas}, date = {2003}, title = {C}}",
        "@anna, @bert, @cas",
    );

    pdf.assert_contains("(A. Müller 2001), (B. Müller 2002), (C. Müller 2003)");
}

#[test]
fn initials_look_at_three_authors_and_at_shorter_initials() {
    let pdf = cite(
        "@book{three, author = {Aal, Els and Bos, Els and Moss, Kim}, date = {2001}, title = {A}}
         @book{moss, author = {Moss, Dana}, date = {2002}, title = {B}}
         @book{long, author = {Smit, Kim Lou}, date = {2003}, title = {C}}
         @book{short, author = {Smit, K.}, date = {2004}, title = {D}}",
        "@three, @moss, @long, @short",
    );

    pdf.assert_contains("(Aal, Bos, and K. Moss 2001), (D. Moss 2002), (Smit 2003), (Smit 2004)");
}

#[test]
fn a_full_bibliography_gives_no_initials_for_works_that_are_not_cited() {
    let body =
        "@moss, @anne\n\n#bibliography(read(\"references.bib\", encoding: none), full: true)";
    let pdf = Project::new()
        .file("references.bib", KONING)
        .render("lang: \"en\"", body);

    pdf.assert_contains("(Moss 2011), (De Koning 2013)");
    assert_eq!(pdf.entries().len(), 4);
    assert!(pdf.entries()[0].starts_with("Jansen"));
}

#[test]
fn a_second_surname_can_start_with_an_accent_in_tex() {
    // On its own Typst reads the surname as a part of the first name
    let file = "@book{a, author = {Garc{\\'i}a {\\'A}lvarez, Juan}, title = {Aa}, date = {2001}}
      @book{b, author = {Van {\\\"O}zil, Kim and {\\O}rsted, H.}, title = {Bb}, date = {2001}}";

    let pdf = cite(file, "@a, @b");

    pdf.assert_contains("(García Álvarez 2001), (Van Özil and Ørsted 2001)");
    pdf.assert_contains("García Álvarez, Juan. 2001. Aa. Özil, Kim Van, and H. Ørsted.");
}

#[test]
fn and_others_becomes_et_al() {
    let file = "@book{one, author = {Smith, John and others}, title = {Aa}, date = {2001}}
      @book{two, author = {Smith, John and Kok, An and others}, title = {Bb}, date = {2001}}
      @book{four, author = {Smith, John and Bos, An and Cole, B. and Dunn, C.}, title = {Cc}, date = {2001}}
      @book{alone, author = {Smith, John}, title = {Dd}, date = {2001}}
      @book{others, editor = {Smith, John and others}, title = {Ee}, date = {2001}}
      @incollection{chapter, author = {Vos, Ina}, editor = {O'Brien, Kim and others}, pages = {3-4},
        booktitle = {Women and others}, title = {Ff}, date = {2001}}";

    for (arguments, and, heading) in [
        ("lang: \"en\"", "and", "Bibliography"),
        ("", "en", "Bibliografie"),
    ] {
        let pdf = cite_with(
            arguments,
            file,
            "@one, @two, @four, @alone, @others. @chapter",
        );

        pdf.assert_contains(
            "(Smith et al. 2001b), (Smith, Kok, et al. 2001), (Smith et al. 2001a), (Smith 2001), \
             (Smith et al. 2001c). (Vos 2001)",
        );
        let entries = pdf.entries_after(heading);
        assert_eq!(entries[0], "Smith, John. 2001. Dd.");
        assert!(
            entries[1].contains(&format!("{and} C. Dunn. 2001a.")),
            "{entries:#?}"
        );
        assert_eq!(entries[2], "Smith, John, et al. 2001b. Aa.");
        assert!(entries[3].starts_with("———, "), "{entries:#?}");
        assert_eq!(entries[4], "Smith, John, An Kok, et al. 2001. Bb.");
        assert!(
            entries[5].contains("Kim O’Brien et al., 3–4."),
            "{entries:#?}"
        );
    }
}

#[test]
fn a_suffix_is_only_in_the_bibliography() {
    let file = "@book{a, author = {King, Jr., Martin Luther}, title = {Aa}, date = {1967}}
      @book{b, author = {King, Ann}, title = {Bb}, date = {1967}}
      @book{c, author = {Davis, III, Sammy}, title = {Cc}, date = {1968}}";

    let pdf = cite(file, "@a, @b, @c");

    pdf.assert_contains("(M. L. King 1967), (A. King 1967), (Davis 1968)");
    pdf.assert_contains("King, Martin Luther, Jr. 1967. Aa.");
}

#[test]
fn the_same_printed_name_is_the_same_name() {
    let file = "@book{a, author = {{World Bank}}, title = {Aa}, date = {2001}}
      @online{b, organization = {World Bank}, title = {Bb}, date = {2001}}
      @report{c, institution = {World Bank}, title = {Cc}, date = {2001}}
      @book{d, author = {de Koning, Anne}, title = {Dd}, date = {2002}}
      @book{e, author = {De Koning, Bo}, title = {Ee}, date = {2002}}
      @book{f, author = {Moss, Kim}, title = {Ff}, date = {2003}}
      @book{g, author = {Moss, Dana}, title = {Gg}, date = {2003}}
      @book{h, author = {{Moss}}, title = {Hh}, date = {2003}}";

    let pdf = cite(file, "@a, @b, @c, @d, @e, @f, @g, @h");

    pdf.assert_contains("(World Bank 2001a), (World Bank 2001b), (World Bank 2001c),");
    pdf.assert_contains("(A. de Koning 2002), (B. De Koning 2002),");
    pdf.assert_contains("(K. Moss 2003), (D. Moss 2003), (Moss 2003)");
    pdf.assert_contains("World Bank. 2001a. Aa. ———. 2001b. “Bb.” ———. 2001c. Cc.");
}

/// Typst itself only prints an author or editor in these forms.
#[test]
fn a_name_that_stands_in_for_an_author_can_be_in_the_sentence() {
    let file =
        "@article{paper, title = {Births}, journaltitle = {The Guardian}, date = {2016-08-25}}
      @article{paper2, title = {Deaths}, journaltitle = {The Guardian}, date = {2016-08-26}}
      @online{site, title = {Salt}, organization = {World Health Organization}, date = {2019},
        url = {https://example.org}}
      @report{report, title = {Aid}, institution = {Raad}, date = {2018}}
      @book{book, title = {Handbook}, date = {2011}}
      @misc{leaflet, title = {A `Real' Leaflet}, date = {2012}}
      @misc{undated, title = {Poster}}
      @book{translated, translator = {de Koning, Anne}, title = {Water}, date = {2001}}
      @book{other, author = {de Koning, Bo}, title = {Fire}, date = {2002}}";
    let prose =
        |key: &str, pages: &str| format!("#cite(<{key}>, form: \"prose\", supplement: [{pages}])");
    let name = |key: &str| format!("#cite(<{key}>, form: \"author\")");
    let body = format!(
        "A {}. B {}. C {}. D {}. E {}. F {}. G {}. H {}. I {}. J {}. K {}.\n\n\
         Names: {}, {}, {}, {}.\n\nNote#footnote[See {}.] and #quote(attribution: [{}])[text]. \
         Bare #cite(<undated>, form: \"prose\") here. Last @other.",
        prose("paper", "1-3"),
        prose("paper", "2"),
        prose("paper2", "4"),
        prose("site", "1"),
        prose("site", "2"),
        prose("report", "1"),
        prose("book", "1"),
        prose("leaflet", "1"),
        prose("undated", "1"),
        prose("translated", "1"),
        prose("translated", "2"),
        name("paper"),
        name("book"),
        name("leaflet"),
        name("translated"),
        prose("site", "3"),
        prose("report", "4"),
    );

    let pdf = cite(file, &body);

    for expected in [
        "A The Guardian (2016a, 1–3). B The Guardian (ibid., 2). C The Guardian (2016b, 4).",
        "D World Health Organization (2019, 1). E World Health Organization (ibid., 2).",
        "F Raad (2018, 1). G Handbook (2011, 1). H “A ‘Real’ Leaflet” (2012, 1). I “Poster” (1).",
        "J A. de Koning (2001, 1). K A. de Koning (ibid., 2).",
        "Names: The Guardian, Handbook, “A ‘Real’ Leaflet”, A. de Koning.",
        "See World Health Organization (2019, 3).",
        "‘text’ Raad (2018, 4). Bare “Poster” here. Last (B. de Koning 2002).",
    ] {
        pdf.assert_contains(expected);
    }
    for (name, count) in [
        ("The Guardian", 5),
        ("World Health", 4),
        ("Raad", 3),
        ("Handbook", 3),
    ] {
        let italic = pdf.markup.matches(&format!("<i>{name}")).count();
        assert_eq!(italic, count, "{name}: {}", pdf.markup);
    }
}

#[test]
fn a_name_in_the_sentence_stays_outside_the_parentheses_next_to_it() {
    let file = "@article{paper, title = {Births}, journaltitle = {The Guardian}, date = {2016}}
      @book{moss, author = {Moss, Kim}, title = {Water}, date = {2011}}";

    let pdf = cite(
        file,
        "A @moss #cite(<paper>, form: \"prose\") @moss b. C @moss #cite(<paper>, form: \"author\") @moss d.",
    );

    pdf.assert_contains("A (Moss 2011) The Guardian (2016) (Moss 2011) b.");
    pdf.assert_contains("C (Moss 2011) The Guardian (Moss 2011) d.");
}

/// Works that are named by an author, an editor, a translator and a newspaper.
const NAMED: &str = "@book{author, author = {Clifford, James}, title = {Routes}, date = {1997}}
@book{editor, editor = {Marcus, George}, title = {Fieldwork}, date = {1998}}
@book{translator, translator = {Vos, Ina}, title = {Salt}, date = {1999}}
@article{paper, title = {Births}, journaltitle = {The Guardian}, date = {2016}}
@book{moss, author = {Moss, Kim}, title = {Water}, date = {2011}}";

const NAMES: [(&str, &str, &str); 4] = [
    ("author", "Clifford", "1997"),
    ("editor", "Marcus", "1998"),
    ("translator", "Vos", "1999"),
    ("paper", "The Guardian", "2016"),
];

#[test]
fn a_citation_next_to_any_name_in_the_sentence_keeps_its_parentheses() {
    let mut body = String::new();
    let mut expected = Vec::new();
    for (key, name, year) in NAMES {
        let prose = format!("#cite(<{key}>, form: \"prose\")");
        let pages = format!("#cite(<{key}>, form: \"prose\", supplement: [3-5])");
        body += &format!("A {prose} @moss b. C @moss {prose} d.\n\n");
        body += &format!("E {pages} @moss[7] f. G @moss[7] {pages} h.\n\n");
        expected.push(format!(
            "A {name} ({year}) (Moss 2011) b. C (Moss 2011) {name} ({year}) d."
        ));
        expected.push(format!(
            "E {name} ({year}, 3–5) (Moss 2011, 7) f. G (Moss 2011, 7) {name} ({year}, 3–5) h."
        ));
    }

    let pdf = cite(NAMED, &body);

    for line in expected {
        pdf.assert_contains(&line);
    }
}

#[test]
fn a_citation_next_to_only_a_name_keeps_its_parentheses() {
    let mut body = String::new();
    let mut expected = Vec::new();
    for (key, name, _) in NAMES {
        let author = format!("#cite(<{key}>, form: \"author\")");
        body += &format!("A {author} @moss b. C @moss {author} d.\n\n");
        expected.push(format!("A {name} (Moss 2011) b. C (Moss 2011) {name} d."));
    }

    let pdf = cite(NAMED, &body);

    for line in expected {
        pdf.assert_contains(&line);
    }
}

#[test]
fn an_author_in_the_sentence_without_a_year_has_no_empty_parentheses() {
    let file = "@book{loos, author = {Loos, Eva}, title = {Salt}}";

    let pdf = cite(
        file,
        "A #cite(<loos>, form: \"prose\") b. C #cite(<loos>, form: \"author\") d.",
    );

    pdf.assert_contains("A Loos b. C Loos d.");
}

#[test]
fn a_set_rule_can_put_every_name_in_the_sentence() {
    for (form, author, paper) in [
        ("prose", "Clifford (1997)", "The Guardian (2016)"),
        ("author", "Clifford", "The Guardian"),
    ] {
        let rule = format!("#set cite(form: \"{form}\")");

        let pdf = cite(NAMED, &format!("{rule}\nA @author b @paper c."));
        pdf.assert_contains(&format!("A {author} b {paper} c."));

        let pdf = cite(NAMED, &format!("A #[{rule}; @author] b @paper c."));
        pdf.assert_contains(&format!("A {author} b (The Guardian 2016) c."));
    }
}

#[test]
fn a_name_in_the_sentence_ignores_the_form_in_a_set_rule() {
    for form in ["year", "full"] {
        let body = format!(
            "#set cite(form: \"{form}\")\n\
             A #cite(<author>, form: \"prose\") b #cite(<paper>, form: \"author\") c."
        );

        let pdf = cite(NAMED, &body);

        pdf.assert_contains("A Clifford (1997) b The Guardian c.");
    }
}

/// The template can't read such a citation, so Typst prints it.
#[test]
fn a_work_that_is_cited_only_inside_context_can_be_in_the_sentence() {
    let pdf = cite(
        NAMED,
        "@moss. #context [A #cite(<author>, form: \"prose\") b #cite(<author>, form: \"author\") c.]",
    );

    pdf.assert_contains("A Clifford (1997) b Clifford c.");
}

#[test]
fn a_name_in_the_sentence_takes_its_pages_from_a_set_rule() {
    for (key, name, year) in NAMES {
        let rule = "#set cite(supplement: [3-5])";
        let body = format!("A #[{rule}; #cite(<{key}>, form: \"prose\")] b.");

        cite(NAMED, &body).assert_contains(&format!("A {name} ({year}, 3–5) b."));
    }
}

#[test]
fn a_year_takes_its_pages_from_a_set_rule() {
    let body = "#set cite(supplement: [3-5])\n\
        A #cite(<author>, form: \"year\") b #cite(<paper>, form: \"year\") c.";

    cite(NAMED, body).assert_contains("A 1997, 3–5 b 2016, 3–5 c.");
}

#[test]
fn a_name_with_a_straight_or_curly_apostrophe_is_the_same_name() {
    let file = "@book{a, author = {O'Brien, Kim}, title = {Aa}, date = {2001}}
      @book{b, author = {O’Brien, Kim}, title = {Bb}, date = {2001}}
      @book{c, author = {O’Brien, Li}, title = {Cc}, date = {2001}}";

    let pdf = cite(file, "@a, @b, @c");

    pdf.assert_contains("(K. O’Brien 2001a), (K. O’Brien 2001b), (L. O’Brien 2001)");
    pdf.assert_contains("O’Brien, Kim. 2001a. Aa. ———. 2001b. Bb. O’Brien, Li. 2001. Cc.");
}

#[test]
fn an_apostrophe_in_a_first_name_can_be_straight_or_curly() {
    let file = "@book{a, author = {Smit, D'Arcy}, title = {Aa}, date = {2001}}
      @book{b, author = {Smit, D’Arcy}, title = {Bb}, date = {2002}}";

    let pdf = cite(file, "@a, @b");

    assert_eq!(pdf.entries(), ["Smit, D’Arcy. 2001. Aa.", "———. 2002. Bb."]);
}

#[test]
fn an_editor_with_t_in_the_name_has_a_curly_apostrophe() {
    let file =
        "@book{a, author = {Moss, Kim}, editor = {Van 't Hof, Jan}, title = {Aa}, date = {2001}}";
    let yaml = "a: { type: book, title: Aa, date: 2001, author: 'Moss, Kim', editor: \"Van 't Hof, Jan\" }";

    for pdf in [cite(file, "@a"), cite_yaml(yaml, "@a")] {
        pdf.assert_contains("Moss, Kim. 2001. Aa. Edited by Jan Van ’t Hof.");
    }
}

const INITIALS: &str = "@book{a, author = {King, Martin Luther}, title = {Aa}, date = {1961}}
  @book{b, author = {King, Jean-Paul}, title = {Bb}, date = {1962}}
  @book{c, editor = {de King, J.-P. F.}, title = {Cc}, date = {1963}}
  @book{d, author = {de King, Anna Maria Bo}, title = {Dd}, date = {1964}}";

#[test]
fn initials_have_a_space_between_them() {
    let pdf = cite(INITIALS, "@a, @b. #cite(<d>, form: \"prose\"), @c.");

    pdf.assert_contains("(M. L. King 1961),");
    pdf.assert_contains("A. M. B. de King (1964), (J.-P. F. de King 1963).");
}

#[test]
fn initials_of_a_hyphenated_name_keep_the_hyphen_without_a_space() {
    let pdf = cite(INITIALS, "@a, @b");

    pdf.assert_contains("(J.-P. King 1962)");
}

/// Typst passes these prefixes on apart from the surname.
#[test]
fn a_separate_prefix_with_t_of_an_editor_has_a_curly_apostrophe() {
    let mut entries = Vec::new();
    for name in [
        "Jan van 't Hof",
        "{van 't} Hof, Jan",
        "family=Hof, given=Jan, prefix=van 't",
    ] {
        let file = format!(
            "@book{{a, author = {{Moss, Kim}}, editor = {{{name}}}, title = {{Aa}}, date = {{2001}}}}"
        );
        entries.extend(cite(&file, "@a").entries());
    }
    let yaml = "a: { type: book, title: Aa, date: 2001, author: 'Moss, Kim',
      editor: { name: Hof, given-name: Jan, prefix: \"van 't\" } }";
    entries.extend(cite_yaml(yaml, "@a").entries());

    assert_eq!(
        entries,
        ["Moss, Kim. 2001. Aa. Edited by Jan van ’t Hof."; 4]
    );
}

#[test]
fn a_separate_prefix_with_t_in_the_book_of_a_chapter_has_a_curly_apostrophe() {
    let file = "@incollection{a, author = {Moss, Kim}, editor = {Jan van 't Hof and Li in 't Veld},
        translator = {{Van 't} Aa, Bo}, booktitle = {Bb}, title = {Aa}, date = {2001}}";

    cite(file, "@a").assert_contains(
        "In Bb, edited by Jan van ’t Hof and Li in ’t Veld, translated by Bo Van ’t Aa.",
    );
}

#[test]
fn only_the_title_of_the_book_of_a_chapter_is_in_italics() {
    let file = "@incollection{a, author = {Moss, Kim}, editor = {Jan van 't Hof},
        booktitle = {Bb}, title = {Aa}, date = {2001}}";
    let pdf = cite(file, "@a");

    let italic: Vec<_> = pdf.markup.split("<i>").skip(1).collect();
    assert_eq!(italic.len(), 1, "{}", pdf.markup);
    assert!(italic[0].starts_with("Bb"), "{}", pdf.markup);
}
