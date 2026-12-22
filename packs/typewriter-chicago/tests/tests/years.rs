//! Years, and the letters after them (P1.3).

use typewriter_chicago_tests::samples::OKELY;
use typewriter_chicago_tests::{Project, cite, cite_yaml};

#[test]
fn letters_follow_the_order_of_the_titles() {
    let pdf = cite(OKELY, "@market[5] and @later. Then @gypsies.");

    pdf.assert_contains("(Okely 1983b, 5) and (Okely 1996). Then (Okely 1983a).");
    assert_eq!(
        pdf.entries(),
        [
            "Okely, Judith. 1983a. Gypsies.",
            "———. 1983b. Markets.",
            "———. 1996. Culture.",
        ]
    );
}

#[test]
fn a_yaml_file_gets_letters_too() {
    let pdf = cite_yaml(
        "market: { type: book, title: Markets, author: 'Okely, Judith', date: 1983 }
gypsies: { type: book, title: { value: Gypsies }, author: ['Okely, Judith'], date: 1983 }
unused: { type: book, title: Albums, author: 'Okely, Judith', date: 1983 }",
        "@market[5] and @gypsies.",
    );

    pdf.assert_contains("(Okely 1983b, 5) and (Okely 1983a).");
}

#[test]
fn letters_ignore_braces_accents_and_capitals_like_the_bibliography() {
    let pdf = cite(
        "@book{z, author = {Vos, Ina}, date = {2001}, title = {Zebra}}
         @book{e, author = {Vos, Ina}, date = {2001}, title = {Één dorp}}
         @book{m, author = {Vos, Ina}, date = {2001}, title = {molens}}
         @book{a, author = {Vos, Ina}, date = {2001}, title = {{Amsterdam} en zijn dorpen}}
         @book{o, author = {Vos, Ina}, date = {2001}, title = {{\\\"O}rebro}}",
        "@z, @e, @m, @a, @o",
    );

    assert_eq!(
        pdf.entries(),
        [
            "Vos, Ina. 2001a. Amsterdam en zijn dorpen.",
            "———. 2001b. Één dorp.",
            "———. 2001c. molens.",
            "———. 2001d. Örebro.",
            "———. 2001e. Zebra.",
        ]
    );
    pdf.assert_contains("(Vos 2001e), (Vos 2001b), (Vos 2001c), (Vos 2001a), (Vos 2001d)");
}

#[test]
fn many_groups_of_works_get_letters() {
    let mut file = String::new();
    let mut body = String::new();
    // Alone, and with other co-authors behind the same "et al."
    for (group, authors) in [
        ("A", ["", ""]),
        ("B", ["", ""]),
        ("C", ["", ""]),
        ("D", ["", ""]),
        ("E", ["", ""]),
        (
            "F",
            [
                " and Bos, A. and Cole, B. and Dunn, C.",
                " and Aal, A. and Cole, B. and Dunn, C.",
            ],
        ),
        (
            "G",
            [
                " and Bos, A. and Cole, B. and Dunn, C.",
                " and Aal, A. and Cole, B. and Dunn, C.",
            ],
        ),
        (
            "H",
            [
                " and Bos, A. and Cole, B. and Dunn, C.",
                " and Aal, A. and Cole, B. and Dunn, C.",
            ],
        ),
    ] {
        for (title, others) in [("Zee", authors[0]), ("Aarde", authors[1])] {
            file += &format!(
                "@book{{{group}{title}, author = {{Name{group}, Kim{others}}}, date = {{2001}},
                  title = {{{title}}}}}\n"
            );
            body += &format!("@{group}{title}[1]. ");
        }
    }
    let pdf = cite(&file, &body);

    for group in ["A", "B", "C", "D", "E", "F", "G", "H"] {
        let others = if group > "E" { " et al." } else { "" };
        pdf.assert_contains(&format!(
            "(Name{group}{others} 2001b, 1). (Name{group}{others} 2001a, 1)."
        ));
    }
    let entries = pdf.entries();
    assert_eq!(entries.len(), 16);
    for (index, entry) in entries.iter().enumerate() {
        let year = ["2001a. Aarde.", "2001b. Zee."][index % 2];
        assert!(entry.ends_with(year), "{entry}");
    }
}

#[test]
fn a_year_on_its_own_has_its_letter() {
    let pdf = cite(
        OKELY,
        "Okely (#cite(<market>, form: \"year\"), 80) en @gypsies.",
    );

    pdf.assert_contains("Okely (1983b, 80) en (Okely 1983a).");
}

#[test]
fn a_work_without_a_year_has_no_empty_places() {
    let file = "@book{notes, author = {Moss, Kim}, title = {Notes}}
      @book{water, author = {Moss, Kim}, date = {2001}, title = {Water}}
      @misc{leaflet, title = {Leaflet}, url = {https://example.org/x}}";

    let pdf = cite(file, "@notes, @water, @leaflet.");

    pdf.assert_contains("(Moss), (Moss 2001), (“Leaflet”).");
    assert!(
        pdf.text().contains("(Moss), (Moss 2001), (“Leaflet”)."),
        "{}",
        pdf.text()
    );
    assert_eq!(
        pdf.entries(),
        [
            "“Leaflet.” https://example.org/x.",
            "Moss, Kim. 2001. Water.",
            "———. Notes.",
        ]
    );
}

#[test]
fn a_date_gives_the_year_that_typst_prints() {
    let entry = |key: &str, date: &str| {
        format!(
            "@book{{{key}, author = {{Ree, A.}}, title = {{T{key}}}, {date}, publisher = {{P}}}}\n"
        )
    };
    let file = entry("a", "date = {1999/2001}")
        + &entry("b", "date = {1999}")
        + &entry("c", "date = {2001}")
        + &entry("d", "date = {2002-05/2003-06-07}")
        + &entry("e", "date = {2003~}")
        + &entry("f", "date = {2004/}")
        + &entry("g", "date = {/2004}")
        + &entry("h", "date = {2004/..}")
        + &entry("i", "date = {200X}")
        + &entry("j", "date = {2009-03-05?}")
        + &entry("k", "year = {2010/2012}")
        + &entry("l", "year = 2010, month = may")
        + &entry("m", "date = {2013-21}")
        + &entry("n", "date = {2013--2014}")
        + &entry("o", "date = {circa 2013}, year = 2013");

    let pdf = cite(&file, "@a @b @c @d @e @f @g @h @i @j @k @l @m @n @o");

    // Typst doesn't understand the last three, so they have no year
    let years: Vec<_> = pdf
        .entries()
        .iter()
        .map(|entry| entry.split(". ").nth(1).unwrap().to_string())
        .collect();
    assert_eq!(
        years,
        [
            "1999", "2001a", "2001b", "2003a", "2003b", "2004a", "2004b", "2004c", "2009a",
            "2009b", "2010a", "2010b", "Tm", "Tn", "To"
        ],
        "{:#?}",
        pdf.entries()
    );
}

#[test]
fn what_an_entry_takes_from_another_decides_its_place_and_letter() {
    let file = "@incollection{early, title = {Aa}, date = {1999}, crossref = {book}}
      @incollection{late, title = {Bb}, xdata = {book}}
      @collection{book, editor = {Pot, Jan}, title = {Cc}, date = {2001}, publisher = {Sage}}
      @book{own, author = {Pot, Jan}, title = {Dd}, date = {2001}}
      @inproceedings{paper, author = {Pot, Jan}, title = {Ee}, eventdate = {2001-05-06},
        eventtitle = {the meeting}, venue = {Utrecht}}
      @article{issue, title = {Ff}, crossref = {journal}}
      @periodical{journal, title = {Potten}, editor = {Pot, Jan}, date = {2001}}";

    let pdf = cite(file, "@early, @late, @book, @own, @paper, @issue");

    pdf.assert_contains(
        "(Pot 2001a), (Pot 2001b), (Pot 2001c), (Pot 2001d), (Pot 2001e), (Pot 2001f)",
    );
}

#[test]
fn a_date_comes_from_the_parent_but_not_from_the_parent_of_that() {
    let file = "a:\n  type: chapter\n  author: 'Pot, An'\n  title: Aa\n  parent:
    type: book\n    title: Zuid\n    parent: { type: book, title: Reeks, date: 2011 }
b:\n  type: book\n  author: 'Pot, An'\n  title: Bb\n  date: 2011\n";

    let pdf = Project::new().file("references.yml", file).render(
        "lang: \"en\"",
        "@a, @b\n\n#bibliography(read(\"references.yml\", encoding: none))",
    );

    pdf.assert_contains("(Pot), (Pot 2011)");
}
