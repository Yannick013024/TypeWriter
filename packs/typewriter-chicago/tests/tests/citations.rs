//! Citations in the text and entries in the bibliography (P1.3).

use typewriter_chicago_tests::{Pdf, Project, assert_close};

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
fn a_translator_can_take_the_place_of_the_author() {
    let pdf = cite(
        "@book{iliad, translator = {Lattimore, Richmond}, date = {1951},
          title = {The Iliad of Homer}, publisher = {University of Chicago Press},
          location = {Chicago}}",
        "@iliad[91-92]",
    );

    pdf.assert_contains("(Lattimore 1951, 91–92)");
    pdf.assert_contains(
        "Lattimore, Richmond, trans. 1951. The Iliad of Homer. \
         Chicago: University of Chicago Press.",
    );
}

const MARQUEZ: &str = "@book{marquez, author = {García Márquez, Gabriel},
  translator = {Grossman, Edith}, date = {1988}, title = {Love in the Time of Cholera},
  publisher = {Cape}, location = {London}}";

#[test]
fn a_translator_next_to_an_author_follows_the_title() {
    let pdf = cite(MARQUEZ, "@marquez[242-55]");

    pdf.assert_contains("(García Márquez 1988, 242–55)");
    pdf.assert_contains(
        "García Márquez, Gabriel. 1988. Love in the Time of Cholera. \
         Translated by Edith Grossman. London: Cape.",
    );
}

#[test]
fn a_later_edition_follows_the_title() {
    let entry = "@book{jenkins, author = {Jenkins, Richard}, date = {2004}, edition = {2},
      title = {Social Identity}, publisher = {Routledge}, location = {London}}";

    cite(entry, "@jenkins")
        .assert_contains("Jenkins, Richard. 2004. Social Identity. 2nd ed. London: Routledge.");
}

const KELLY: &str = "@incollection{kelly, author = {Kelly, John D.}, date = {2010},
  title = {Seeing Red: Mao Fetishism and the Moral Economy of War},
  booktitle = {Anthropology and Global Counterinsurgency}, pages = {67--83},
  editor = {Kelly, John D. and Jauregui, Beatrice and Mitchell, Sean T. and Walton, Jeremy},
  publisher = {University of Chicago Press}, location = {Chicago}}";

#[test]
fn a_chapter_names_its_book() {
    let pdf = cite(KELLY, "@kelly[77]");

    pdf.assert_contains("(Kelly 2010, 77)");
    pdf.assert_contains(
        "Kelly, John D. 2010. “Seeing Red: Mao Fetishism and the Moral Economy of War.” \
         In Anthropology and Global Counterinsurgency, edited by John D. Kelly, \
         Beatrice Jauregui, Sean T. Mitchell, and Jeremy Walton, 67–83. \
         Chicago: University of Chicago Press.",
    );
    assert!(pdf.markup.contains("<i>Anthropology"), "{}", pdf.markup);
}

#[test]
fn a_question_mark_replaces_the_full_stop_of_a_title() {
    let entry = "@incollection{why, author = {Moss, Kim}, date = {2010}, title = {Why Walk?},
      booktitle = {Moving}, publisher = {Sage}, location = {London}}";

    cite(entry, "@why").assert_contains("Moss, Kim. 2010. “Why Walk?” In Moving. London: Sage.");
    let book = entry.replace("incollection", "book");
    cite(&book, "@why").assert_contains("Moss, Kim. 2010. Why Walk? London: Sage.");
}

const WEINSTEIN: &str = "@article{weinstein, author = {Weinstein, Joshua I.}, date = {2009},
  title = {The Market in Plato's Republic}, journaltitle = {Classical Philology},
  volume = {104}, pages = {439--458}}";

#[test]
fn an_article_in_a_printed_journal() {
    let pdf = cite(WEINSTEIN, "@weinstein[440]");

    pdf.assert_contains("(Weinstein 2009, 440)");
    pdf.assert_contains(
        "Weinstein, Joshua I. 2009. “The Market in Plato’s Republic.” \
         Classical Philology 104:439–58.",
    );
    assert!(
        pdf.markup.contains("<i>Classical Philology</i>"),
        "{}",
        pdf.markup
    );
}

const KOSSINETS: &str = "@article{kossinets, author = {Kossinets, Gueorgi and Watts, Duncan J.},
  date = {2009}, title = {Origins of Homophily}, journaltitle = {American Journal of Sociology},
  volume = {115}, number = {2}, pages = {405--450}, doi = {10.1086/599247},
  url = {https://example.org/599247}, urldate = {2010-02-28}}";

#[test]
fn the_issue_of_a_journal_follows_the_volume() {
    cite(KOSSINETS, "@kossinets").assert_contains("American Journal of Sociology 115(2): 405–50.");
}

#[test]
fn an_online_article_has_an_access_date_and_a_doi() {
    let pdf = cite(KOSSINETS, "@kossinets[411]");

    pdf.assert_contains("(Kossinets and Watts 2009, 411)");
    pdf.assert_contains("405–50. Accessed February 28, 2010. doi:10.1086/599247.");
    assert!(!pdf.contains("example.org"), "{}", pdf.text());
}

const STOLBERG: &str = "@article{stolberg, author = {Stolberg, Sheryl Gay and Pear, Robert},
  date = {2010-02-27}, title = {Wary Centrists Posing Challenge}, journaltitle = {New York Times},
  url = {https://example.org/health.html}, urldate = {2010-02-28}}";

#[test]
fn an_online_article_without_a_doi_has_a_url() {
    let pdf = cite(STOLBERG, "@stolberg");

    pdf.assert_contains("Accessed February 28, 2010. https://example.org/health.html.");
}

#[test]
fn a_newspaper_article_has_a_day() {
    let pdf = cite(STOLBERG, "@stolberg");

    pdf.assert_contains("(Stolberg and Pear 2010)");
    pdf.assert_contains(
        "Stolberg, Sheryl Gay, and Robert Pear. 2010. “Wary Centrists Posing Challenge.” \
         New York Times, February 27. Accessed",
    );
}

const HOEBINK: &str = "@article{hoebink, author = {Hoebink, Paul}, date = {2014-04-29},
  title = {Geen goede gronden}, journaltitle = {De Gelderlander},
  url = {https://example.org/a}, urldate = {2014-05-02}}";

#[test]
fn dates_follow_the_language() {
    let pdf = cite_with("", HOEBINK, "@hoebink");

    pdf.assert_contains("De Gelderlander, 29 april. Geraadpleegd op 2 mei 2014. https:");
}

#[test]
fn a_work_without_an_author_goes_by_the_name_of_its_newspaper() {
    let entry = "@article{guardian, date = {2016-08-25}, title = {High Birth Rates},
      journaltitle = {The Guardian}}";

    let pdf = cite(entry, "@guardian");

    pdf.assert_contains("(The Guardian 2016)");
    pdf.assert_contains("The Guardian. 2016. “High Birth Rates.” August 25.");
}

const KAMP: &str = "@article{kamp, author = {Kamp, David}, date = {2006-04-23},
  title = {Deconstructing Dinner}, journaltitle = {New York Times},
  note = {Review of \\emph{The Omnivore's Dilemma}, by Michael Pollan}}";

#[test]
fn a_review_names_the_reviewed_work() {
    let pdf = cite(KAMP, "@kamp");

    pdf.assert_contains("(Kamp 2006)");
    pdf.assert_contains(
        "Kamp, David. 2006. “Deconstructing Dinner.” Review of The Omnivore’s Dilemma, \
         by Michael Pollan. New York Times, April 23.",
    );
    assert!(
        pdf.markup.contains("<i>The Omnivore’s Dilemma</i>"),
        "{}",
        pdf.markup
    );
}

#[test]
fn a_thesis_names_its_kind_and_university() {
    let pdf = cite(
        "@thesis{choi, author = {Choi, Mihwa}, date = {2008}, type = {PhD diss.},
          title = {Contesting Imaginaires}, institution = {University of Chicago}}",
        "@choi",
    );

    pdf.assert_contains("(Choi 2008)");
    pdf.assert_contains(
        "Choi, Mihwa. 2008. “Contesting Imaginaires.” PhD diss., University of Chicago.",
    );
}

const ADELMAN: &str = "@inproceedings{adelman, author = {Adelman, Rachel}, date = {2009},
  title = {Such Stuff as Dreams Are Made On}, eventdate = {2009-11-21},
  eventtitle = {the annual meeting for the Society of Biblical Literature},
  venue = {New Orleans, Louisiana}}";

#[test]
fn a_conference_paper_names_the_conference() {
    let pdf = cite(ADELMAN, "@adelman");

    pdf.assert_contains("(Adelman 2009)");
    pdf.assert_contains(
        "Adelman, Rachel. 2009. “Such Stuff as Dreams Are Made On.” Paper presented at the \
         annual meeting for the Society of Biblical Literature, New Orleans, Louisiana, \
         November 21.",
    );
}

#[test]
fn a_dutch_conference_keeps_its_own_article() {
    let entry = "@inproceedings{paper, author = {Voorbeeld, Sam}, date = {2012-05-03},
      title = {Lopen}, eventtitle = {het jaarcongres}, venue = {Utrecht}}";

    cite_with("", entry, "@paper")
        .assert_contains("“Lopen.” Paper gepresenteerd op het jaarcongres, Utrecht.");
}

#[test]
fn a_website_has_an_access_date_and_a_url() {
    let pdf = cite(
        "@online{google, author = {{Google}}, date = {2009}, title = {Google Privacy Policy},
          note = {Last modified March 11}, urldate = {2009-07-19},
          url = {https://example.org/privacy.html}}",
        "@google",
    );

    pdf.assert_contains("(Google 2009)");
    pdf.assert_contains(
        "Google. 2009. “Google Privacy Policy.” Last modified March 11. \
         Accessed July 19, 2009. https://example.org/privacy.html.",
    );
}

#[test]
fn a_video_describes_its_kind() {
    let pdf = cite(
        "@online{rosling, author = {Rosling, Hans}, date = {2015}, title = {How to End Poverty},
          note = {YouTube video, 5:53, posted September 23, 2015},
          url = {https://example.org/watch.html}}",
        "@rosling",
    );

    pdf.assert_contains(
        "Rosling, Hans. 2015. “How to End Poverty.” YouTube video, 5:53, \
         posted September 23, 2015. https://example.org/watch.html.",
    );
}

const KONING: &str = "@book{anne, author = {de Koning, Anne}, date = {2013}, title = {Dorpen}}
@book{martijn, author = {de Koning, Martijn}, date = {2012}, title = {Steden}}
@book{moss, author = {Moss, Kim}, date = {2011}, title = {Water}}
@book{jansen, author = {Jansen, Kim}, date = {2010}, title = {Vuur}}";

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

/// The bibliography, without the space of its line breaks.
fn entries(pdf: &Pdf) -> Vec<String> {
    entries_after(pdf, "Bibliography")
}

fn entries_after(pdf: &Pdf, heading: &str) -> Vec<String> {
    let lines = (2..=pdf.pages.len()).flat_map(|page| pdf.body(page));
    let mut entries: Vec<String> = Vec::new();
    for line in lines.skip_while(|line| line.text != heading).skip(1) {
        if line.left < 73.0 {
            entries.push(line.text.clone());
        } else if let Some(entry) = entries.last_mut() {
            entry.push(' ');
            entry.push_str(&line.text);
        }
    }
    entries
}

#[test]
fn the_bibliography_ignores_a_surname_prefix_when_sorting() {
    let pdf = cite(KONING, "@moss @anne @martijn @jansen");

    assert_eq!(
        entries(&pdf),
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
        entries(&pdf),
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

const OKELY: &str = "@book{market, author = {Okely, Judith}, date = {1983}, title = {Markets}}
@book{gypsies, author = {Okely, Judith}, date = {1983}, title = {Gypsies}}
@book{later, author = {Okely, Judith}, date = {1996}, title = {Culture}}";

#[test]
fn letters_follow_the_order_of_the_titles() {
    let pdf = cite(OKELY, "@market[5] and @later. Then @gypsies.");

    pdf.assert_contains("(Okely 1983b, 5) and (Okely 1996). Then (Okely 1983a).");
    assert_eq!(
        entries(&pdf),
        [
            "Okely, Judith. 1983a. Gypsies.",
            "———. 1983b. Markets.",
            "———. 1996. Culture.",
        ]
    );
}

/// Like `cite`, with a bibliography in the YAML format of Typst.
fn cite_yaml(entries: &str, body: &str) -> Pdf {
    let body = format!("{body}\n\n#bibliography(read(\"references.yml\", encoding: none))");
    Project::new()
        .file("references.yml", entries)
        .render("lang: \"en\"", &body)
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
fn page_ranges_have_a_dash_in_dutch_too() {
    cite_with("", KELLY, "@kelly").assert_contains("Walton, 67–83.");
}

#[test]
fn the_note_of_a_book_follows_the_publisher() {
    let entry = "@book{argonauts, author = {Malinowski, Bronislaw}, date = {1989},
      title = {Argonauts of the Western Pacific}, publisher = {Routledge},
      location = {London}, note = {(1922)}}";

    cite(entry, "@argonauts").assert_contains("Pacific. London: Routledge. (1922).");
}

#[test]
fn a_title_with_its_own_full_stop_gets_no_second_one() {
    let entry = "@incollection{etc, author = {Moss, Kim}, date = {2010}, title = {Paths etc.},
      booktitle = {Moving}, publisher = {Sage}, location = {London}}";

    cite(entry, "@etc").assert_contains("“Paths etc.” In Moving.");
}

#[test]
fn the_bibliography_lists_only_cited_works() {
    let pdf = cite(KONING, "@moss and @jansen");

    assert_eq!(
        entries(&pdf),
        ["Jansen, Kim. 2010. Vuur.", "Moss, Kim. 2011. Water."]
    );
}

#[test]
fn a_review_can_do_without_a_title() {
    let entry = "@article{thorp, author = {Thorp, Rosemary}, date = {1990},
      note = {Review of \\emph{The Other Path}, by Hernando de Soto}, volume = {22},
      journaltitle = {Journal of Latin American Studies}, number = {2}, pages = {403--405}}";

    cite(entry, "@thorp").assert_contains(
        "Thorp, Rosemary. 1990. Review of The Other Path, by Hernando de Soto. \
         Journal of Latin American Studies 22(2): 403–5.",
    );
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
        entries(&pdf),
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
    let entries = entries(&pdf);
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
fn quotation_marks_and_apostrophes_in_an_entry_are_curly() {
    let pdf = cite(
        "@book{obrien, author = {O'Brien, Kim}, date = {2001}, title = {'Real' Life in \"Town\"},
           publisher = {L'Atelier}}
         @article{such, author = {Moss, Kim}, date = {2002}, volume = {3}, pages = {1--2},
           title = {'Such Stuff' and ``Dreams'' in \"God's\" Town}, journaltitle = {L'Homme}}
         @book{hart, author = {'t Hart, Jan}, date = {2003}, title = {'t Hert en de jaren '80}}
         @article{express, date = {2004-05-01}, title = {Nieuws}, journaltitle = {L'Express}}",
        "@obrien, @such, @hart, @express",
    );

    pdf.assert_contains("(O’Brien 2001), (Moss 2002), (’t Hart 2003), (L’Express 2004)");
    pdf.assert_contains("O’Brien, Kim. 2001. ‘Real’ Life in “Town”. L’Atelier.");
    // Inside the quotation marks of a title there are single ones
    pdf.assert_contains("“‘Such Stuff’ and ‘Dreams’ in ‘God’s’ Town.” L’Homme 3:1–2.");
    pdf.assert_contains("’t Hert en de jaren ’80.");
    pdf.assert_contains("L’Express. 2004. “Nieuws.”");
}

#[test]
fn dots_and_apostrophes_stay_in_titles_and_urls() {
    let pdf = cite(
        "@online{wait, author = {Moss, Kim}, date = {2001}, title = {Wait...},
           url = {https://example.org/a..b/it's?q=\"x\"}}
         @book{dots, author = {Moss, Kim}, date = {2002}, title = {And ... Then?!}}",
        "@wait, @dots",
    );

    pdf.assert_contains("“Wait...” https://example.org/a..b/it's?q=");
    pdf.assert_contains("2002. And ... Then?!");
    assert!(!pdf.contains("Then?!."), "{}", pdf.text());
}

#[test]
fn an_edited_collection_is_a_book() {
    let entry = "@collection{wc, editor = {Clifford, James and Marcus, George E.}, date = {1986},
      title = {Writing Culture}, publisher = {University of California Press},
      location = {Berkeley}}";
    let pdf = cite(entry, "@wc");

    pdf.assert_contains(
        "Clifford, James, and George E. Marcus, eds. 1986. Writing Culture. \
         Berkeley: University of California Press.",
    );
    assert!(
        pdf.markup.contains("<i>Writing Culture.</i>"),
        "{}",
        pdf.markup
    );
}

#[test]
fn an_article_without_a_volume_keeps_its_issue_and_pages() {
    let article = |key: &str, rest: &str| {
        format!(
            "@article{{{key}, author = {{Name{key}, Els}}, title = {{T}}, journaltitle = {{Etnofoor}}, {rest}}}\n"
        )
    };
    let file = article("a", "number = {2}, pages = {11--29}, date = {2019}")
        + &article("b", "pages = {11--29}, date = {2019}")
        + &article("c", "date = {2019}")
        + &article("d", "number = {2}, pages = {11--29}, date = {2019-05}")
        + &article("e", "date = {2019-05}");

    let english = cite(&file, "@a, @b, @c, @d, @e");
    english.assert_contains("“T.” Etnofoor, no. 2: 11–29. Nameb");
    english.assert_contains("“T.” Etnofoor, 11–29. Namec");
    english.assert_contains("“T.” Etnofoor. Named");
    english.assert_contains("“T.” Etnofoor, no. 2 (May): 11–29. Namee");
    english.assert_contains("“T.” Etnofoor, May.");
    let dutch = cite_with("", &file, "@a, @b, @c, @d, @e");
    dutch.assert_contains("“T.” Etnofoor, nr. 2: 11–29. Nameb");
    dutch.assert_contains("“T.” Etnofoor, nr. 2 (mei): 11–29.");
}

#[test]
fn a_report_names_its_institution() {
    let entry = "@report{who, author = {Moss, Kim}, date = {2001}, title = {Water},
      institution = {World Health Organization}, location = {Geneva}}";

    cite(entry, "@who")
        .assert_contains("Moss, Kim. 2001. Water. Geneva: World Health Organization.");
}

#[test]
fn a_conference_paper_names_the_book_it_is_in() {
    let pdf = cite(
        "@inproceedings{paper, author = {Moss, Kim}, date = {2001}, title = {Water},
          booktitle = {Proceedings of the Rivers Meeting}, editor = {Aal, Els}, pages = {12--20},
          publisher = {Sage}, location = {London}}
         @inproceedings{both, author = {Smit, Kim}, date = {2002}, title = {Vuur},
          booktitle = {Fires}, eventtitle = {the annual meeting}, venue = {Utrecht}}",
        "@paper @both",
    );

    pdf.assert_contains(
        "“Water.” In Proceedings of the Rivers Meeting, edited by Els Aal, 12–20. London: Sage.",
    );
    pdf.assert_contains("“Vuur.” Paper presented at the annual meeting, Utrecht. In Fires.");
}

#[test]
fn a_website_without_an_author_goes_by_its_organisation() {
    let pdf = cite(
        "@online{who, organization = {World Health Organization}, date = {2001}, title = {Water},
          url = {https://example.org/water}}",
        "@who",
    );

    pdf.assert_contains("(World Health Organization 2001)");
    pdf.assert_contains("World Health Organization. 2001. “Water.” https:");
    assert_eq!(
        pdf.markup
            .matches("<i>World Health Organization</i>")
            .count(),
        2,
        "{}",
        pdf.markup
    );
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
fn a_newspaper_is_in_italics_in_the_text_and_in_the_bibliography() {
    let file =
        "@article{guardian, date = {2016-08-25}, title = {Births}, journaltitle = {The Guardian}}
      @article{pear, author = {Pear, Robert}, date = {2010-02-27}, title = {Votes},
        journaltitle = {New York Times}}";

    let pdf = cite(file, "@guardian, @pear");

    assert_eq!(
        pdf.markup.matches("<i>The Guardian</i>").count(),
        2,
        "{}",
        pdf.markup
    );
    assert!(
        pdf.markup.contains("<i>New York Times</i>"),
        "{}",
        pdf.markup
    );
}

#[test]
fn articles_chapters_and_websites_from_a_yaml_file() {
    let pdf = cite_yaml(
        "article:
  type: article
  title: The Market
  author: 'Weinstein, Joshua I.'
  date: 2009
  page-range: 439-458
  parent: { type: periodical, title: Classical Philology, volume: 104 }
news:
  type: article
  title: Births
  date: 2016-08-25
  parent: { type: newspaper, title: The Guardian }
chapter:
  type: chapter
  title: Seeing Red
  author: 'Kelly, John D.'
  date: 2010
  page-range: 67-83
  parent:
    type: anthology
    title: Anthropology
    editor: 'Walton, Jeremy'
    publisher: { name: Sage, location: London }
site:
  type: web
  title: Water
  author: 'Moss, Kim'
  date: 2001
  url: { value: 'https://example.org/water', date: 2010-02-28 }
",
        "@article[440], @news, @chapter[77], @site",
    );

    pdf.assert_contains(
        "(Weinstein 2009, 440), (The Guardian 2016), (Kelly 2010, 77), (Moss 2001)",
    );
    pdf.assert_contains("“The Market.” Classical Philology 104:439–58.");
    pdf.assert_contains("The Guardian. 2016. “Births.” August 25.");
    pdf.assert_contains(
        "“Seeing Red.” In Anthropology, edited by Jeremy Walton, 67–83. London: Sage.",
    );
    pdf.assert_contains("“Water.” Accessed February 28, 2010. https://example.org/water.");
}

#[test]
fn a_full_bibliography_gives_no_initials_for_works_that_are_not_cited() {
    let body =
        "@moss, @anne\n\n#bibliography(read(\"references.bib\", encoding: none), full: true)";
    let pdf = Project::new()
        .file("references.bib", KONING)
        .render("lang: \"en\"", body);

    pdf.assert_contains("(Moss 2011), (De Koning 2013)");
    assert_eq!(entries(&pdf).len(), 4);
    assert!(entries(&pdf)[0].starts_with("Jansen"));
}

#[test]
fn no_marks_of_the_style_stay_behind() {
    let file = "@book{rule, author = {Moss, Kim}, date = {2001}, title = {The $a^2$ Rule}}
      @book{emph, author = {Moss, Kim}, date = {2002}, title = {On \\emph{Who Walks?}}}
      @misc{none, title = {Leaflet}}";

    let pdf = cite(file, "@rule @emph @none");

    let mark = |character: char| ('\u{E000}'..='\u{F8FF}').contains(&character);
    assert!(!pdf.text().contains(mark), "{:?}", pdf.text());
    pdf.assert_contains("On Who Walks?");
    assert!(!pdf.contains("Walks?."), "{}", pdf.text());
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
        entries(&pdf),
        [
            "“Leaflet.” https://example.org/x.",
            "Moss, Kim. 2001. Water.",
            "———. Notes.",
        ]
    );
}

#[test]
fn a_bib_file_is_read_like_typst_reads_it() {
    // All by the same author from the same year, so every one needs a letter
    let file = "Notes with \"one mark outside the entries.
      @comment{jabref-meta: \"x;}
      % @book{no, title = {Not this one}}
      @string{moss = \"Moss, \" # {Kim}}
      @article{joined, month = \"10~\" # jan, author = {Moss, Kim}, title = {E}, date = {2001}}
      @book{comment, % author = {Smit, Els}, \"a mark
        author = {Moss, Kim}, % another
        title = {D}, date = {2001} % the last
      } @book{sameline, author = moss, title = \"C {\\\"o} @book{x\", year = 2001}
      @BOOK{ capitals , AUTHOR = \"Moss, Kim\" , TITLE = {B, with = signs}, Year = \"2001\" , }
      @misc{at, author = {Moss, Kim}, date = {2001}, title = {Ants
@book{inside, title = {No}}}}";

    let pdf = cite(file, "@at, @capitals, @sameline, @comment, @joined.");

    pdf.assert_contains("(Moss 2001a), (Moss 2001b), (Moss 2001c), (Moss 2001d), (Moss 2001e).");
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
    let entries = entries(&pdf);
    assert_eq!(entries.len(), expected.len(), "{entries:#?}");
    for (entry, name) in entries.iter().zip(expected) {
        assert!(entry.starts_with(name), "{name} in {entries:#?}");
    }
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
    let years: Vec<_> = entries(&pdf)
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
        entries(&pdf)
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
fn a_yaml_file_is_read_like_typst_reads_it() {
    let pdf = cite_yaml(
        "chapter: { type: chapter, title: Aa, date: 2011,
  parent: { type: book, title: Bundel, editor: ['Pot, Jan'], publisher: P } }
own: { type: book, title: Bb, author: ['Pot, Jan'], date: 2011, publisher: P }
undated: { type: chapter, title: Cc, parent: [{ type: anthology, title: Bundel,
  editor: { name: Pot, given-name: Jan }, date: 2011-05 }] }
translated: { type: chapter, title: Dd, date: 2011, parent: { type: book, title: Bundel,
  affiliated: [{ role: translator, names: ['Pot, Jan'] }] } }
plain: { type: book, title: Aa, author: Anne de Wit, date: 2011 }
dictionary: { type: book, title: Bb, date: 2011, author: { name: Wit, prefix: Anne de } }
kok: { type: book, title: Aa, author: 'Kok, An', date: 2011 }
paper: { type: article, title: Aa, date: 2011, parent: [
  { type: conference, title: Zz }, { type: proceedings, title: Los } ] }
loose: { type: misc, title: Los, date: 2011, parent: { type: misc, title: Zz } }
issue: { type: article, title: Bb, date: 2011, parent: { title: Los, publisher: P } }",
        "@chapter, @own, @undated, @translated, @plain, @dictionary, @kok, @paper, @loose, @issue.",
    );

    // Typst doesn't use the translator of the book for a chapter
    pdf.assert_contains("(Pot 2011a), (Pot 2011b), (Pot 2011c), (“Dd” 2011),");
    pdf.assert_contains("(Anne de Wit 2011a), (Anne de Wit 2011b), (Kok 2011),");
    pdf.assert_contains("(“Aa” 2011), (“Los” 2011b), (Los 2011a).");
    let entries = entries(&pdf);
    let starts = [
        "“Aa", "“Dd", "Kok", "Los", "“Los", "Pot", "—", "—", "Wit", "—",
    ];
    assert_eq!(entries.len(), starts.len(), "{entries:#?}");
    for (entry, start) in entries.iter().zip(starts) {
        assert!(entry.starts_with(start), "{start} in {entries:#?}");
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
    let names: Vec<_> = entries(&pdf)
        .iter()
        .map(|entry| entry.split(" 2001").next().unwrap().to_string())
        .collect();
    assert_eq!(
        names,
        ["Molens.", "“Molens.”", "Nieuwe Molens.", "Raad.", "———."]
    );
}

#[test]
fn only_newspapers_websites_and_reports_go_by_another_name_than_their_title() {
    let rest =
        "publisher = {Sage}, organization = {Raad}, institution = {Raad}, booktitle = {Bundel},
        date = {2001}";
    let entry =
        |kind: &str, title: &str| format!("@{kind}{{{kind}, title = {{{title}}}, {rest}}}\n");
    let file = entry("book", "The Bridge")
        + &entry("collection", "De Akker")
        + &entry("incollection", "Een Cel")
        + &entry("inproceedings", "Dorpen?")
        + &entry("thesis", "'t Eiland")
        + &entry("unpublished", "A Farm")
        + &entry("misc", "Één Gat");

    for arguments in ["lang: \"en\"", ""] {
        let pdf = cite_with(
            arguments,
            &file,
            "@book, @collection, @incollection, @inproceedings, @thesis, @unpublished, @misc",
        );

        pdf.assert_contains("(The Bridge 2001), (De Akker 2001), (“Een Cel” 2001),");
        pdf.assert_contains(
            "(“Dorpen?” 2001), (“’t Eiland” 2001), (“A Farm” 2001), (“Één Gat” 2001)",
        );
        // The article at the start of a title doesn't count
        pdf.assert_contains(
            "De Akker. 2001. Sage. The Bridge. 2001. Sage. “Een Cel.” 2001. In Bundel",
        );
        pdf.assert_contains("“Dorpen?” 2001. In Bundel");
        let mut places = [
            "Akker.",
            "Bridge.",
            "Cel.”",
            "Dorpen?”",
            "Één Gat.”",
            "Eiland.”",
            "Farm.”",
        ]
        .map(|title| pdf.text().rfind(title).unwrap());
        assert!(places.is_sorted(), "{}", pdf.text());
        places.sort();
        for title in ["The Bridge", "De Akker"] {
            let italic = pdf.markup.matches(&format!("<i>{title}")).count();
            assert_eq!(italic, 2, "{title}: {}", pdf.markup);
        }
    }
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
    let starts: Vec<_> = entries(&pdf)
        .iter()
        .map(|entry| entry[..6].to_string())
        .collect();
    assert_eq!(starts[..4], ["Forum.", "The Gu", "De Hog", "Moss, "]);
}

#[test]
fn an_empty_field_is_like_a_missing_one() {
    let file = "@book{a, author={}, editor={Pot, Jan}, title={Aa}, date={2001}, publisher={P}}
      @book{b, author = \"\", editor = { }, translator = {}, title = {Bb}, date = {2001}}
      @book{c, author = {Pot, Jan}, title = {Cc}, date = {}, year = {2001}, publisher = {}}
      @book{d, title = {Dd}, date = {2001}, author = {}}";

    let bib = cite(file, "@a, @b, @c, @d");
    bib.assert_contains("(Pot 2001a), (Bb 2001), (Pot 2001b), (Dd 2001)");
    bib.assert_contains("Bb. 2001. Dd. 2001. Pot, Jan, ed. 2001a. Aa. P. ———. 2001b. Cc.");

    let yaml = cite_yaml(
        "a: { type: book, title: Aa, author: '', editor: 'Pot, Jan', date: 2001 }
b: { type: book, title: Bb, author: [], date: 2001, publisher: '' }
c: { type: book, title: Cc, author: 'Pot, Jan', date: 2001 }",
        "@a, @b, @c",
    );
    yaml.assert_contains("(Pot 2001a), (Bb 2001), (Pot 2001b)");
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
fn a_formula_in_a_name_or_title_shows_no_key_and_keeps_the_style() {
    let file = "@misc{keya, title = {The $a^2$ Rule}, date = {2001}}
      @misc{keyb, title = {$x$ or Not?}, date = {2002}}
      @book{keyc, author = {Moss, Kim}, title = {The $b$ Book?}, date = {2003}, publisher = {P}}
      @online{keyd, author = {Moss, Kim}, title = {Why $c$ 'Works'?}, date = {2004},
        url = {https://example.org}}
      @article{keye, author = {Moss, Kim}, title = {T}, journaltitle = {Journal of $d$ Rays},
        volume = {3}, pages = {4--5}, date = {2005}}
      @article{keyf, title = {T}, journaltitle = {The $e$ Post}, date = {2006-05-01}}";

    let pdf = cite(file, "@keya, @keyb, @keyc, @keyd, @keye, @keyf.");

    assert!(!pdf.contains("key"), "{}", pdf.text());
    pdf.assert_contains("“The 𝑎2 Rule.” 2001.");
    pdf.assert_contains("“𝑥 or Not?” 2002.");
    pdf.assert_contains("The 𝑏 Book? P.");
    pdf.assert_contains("“Why 𝑐 ‘Works’?” https:");
    pdf.assert_contains("The 𝑒 Post. 2006. “T.” May 1.");
    for italic in [
        "<i>The </i>",
        "Book?</i>",
        "<i>Journal of </i>",
        "Rays</i>",
        "Post</i>",
    ] {
        assert!(pdf.markup.contains(italic), "{italic}: {}", pdf.markup);
    }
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
fn a_name_that_ends_with_a_full_stop_gets_no_second_one() {
    let file = "@online{apple, organization = {Apple Inc.}, title = {T}, date = {2009}}
      @article{who, title = {T}, journaltitle = {Who Cares?}, date = {2010}}
      @report{penguin, title = {T}, institution = {Penguin Ltd.}, date = {2011}}";

    let pdf = cite(file, "@apple, @who, @penguin");

    pdf.assert_contains("Apple Inc. 2009.");
    pdf.assert_contains("Who Cares? 2010.");
    pdf.assert_contains("Penguin Ltd. 2011.");
}

#[test]
fn quotation_marks_of_tex_and_short_years_are_curly() {
    let file = "@online{a, author = {Moss, Kim}, title = {`Such Stuff' in the '60s}, date = {2001}}
      @book{b, author = {Moss, Kim}, title = {``It's `real\u{27}'' or '90}, date = {2002}}
      @book{c, author = {Moss, Kim}, title = {He Said \"It's 'Real'\"}, date = {2003}}
      @book{d, author = {Moss, Kim}, title = {'\"Real\" Life'}, date = {2004}}
      @book{e, author = {J.~Smit}, title = {Pages~of Life}, date = {2006}}";

    let pdf = cite(file, "@a, @b, @c, @d, @e");

    pdf.assert_contains("“‘Such Stuff’ in the ’60s.”");
    pdf.assert_contains("“It’s ‘real’” or ’90.");
    pdf.assert_contains("He Said “It’s ‘Real’”.");
    pdf.assert_contains("‘“Real” Life’.");
    // In TeX this is a space where a line can't end
    assert!(!pdf.contains("~"), "{}", pdf.text());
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
        let entries = entries_after(&pdf, heading);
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
fn an_article_that_goes_by_its_journal_has_no_loose_full_stop() {
    let file = "@article{year, title = {Aa}, journaltitle = {The Guardian}, date = {2001}}
      @article{online, title = {Bb}, journaltitle = {The Guardian}, date = {2002},
        url = {https://example.org}, urldate = {2003-01-02}}
      @article{issue, title = {Cc}, journaltitle = {The Guardian}, number = {3}, date = {2003}}
      @article{pages, title = {Dd}, journaltitle = {The Guardian}, pages = {4}, date = {2004}}";

    let pdf = cite(file, "@year, @online, @issue, @pages");

    pdf.assert_contains("2001. “Aa.” ———. 2002. “Bb.” Accessed January 2, 2003. https:");
    pdf.assert_contains("2003. “Cc.” no. 3. ———. 2004. “Dd.” 4.");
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
fn an_entry_takes_only_what_belongs_to_its_kind_from_another() {
    let file = "@book{parent, author = {Aal, Els}, editor = {Bos, Els}, translator = {Cole, Els},
        publisher = {Sage}, school = {Dorp}, title = {Parent}, date = {2001}}
      @reference{a, title = {Aa}, crossref = {parent}, date = {1990}}
      @misc{b, title = {Bb}, crossref = {parent}, date = {1990}}
      @thesis{c, title = {Cc}, xdata = {none, parent}}
      @patent{d, author = {Dunn, Els}, title = {Dd}, crossref = {parent}}
      @suppbook{e, organization = {Zee}, title = {Ee}, date = {2001}}";

    let pdf = cite(file, "@a, @b, @c, @d, @e, @parent");

    pdf.assert_contains(
        "(Bos 2001), (Aal 1990), (Aal 2001a), (Dunn 2001), (“Ee” 2001), (Aal 2001b)",
    );
    let entries = entries(&pdf);
    let starts = [
        "Aal, Els. 1990",
        "———. 2001a",
        "———. 2001b",
        "Bos",
        "Dunn",
        "“Ee",
    ];
    for (entry, start) in entries.iter().zip(starts) {
        assert!(entry.starts_with(start), "{start} in {entries:#?}");
    }
}

#[test]
fn an_empty_field_can_have_comments_around_it() {
    let file = "@book{a, % one
        author = {}, % two
        editor = {Pot, Jan}, title = {Aa}, % three
        date = {} % four
      }";

    cite(file, "@a").assert_contains("(Pot)");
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

#[test]
fn italics_in_a_title_that_takes_the_place_of_a_name_become_upright() {
    let file = "@book{a, title = {On \\emph{Water}}, date = {2001}}";

    let pdf = cite(file, "@a");

    pdf.assert_contains("On Water. 2001.");
    // The PDF has the italic and the upright part as separate pieces
    assert_eq!(pdf.markup.matches("<i>On").count(), 2, "{}", pdf.markup);
    assert!(!pdf.markup.contains("<i>Water"), "{}", pdf.markup);
}

#[test]
fn only_an_editor_with_the_role_of_editor_takes_the_place_of_the_author() {
    let file =
        "@book{a, editor = {Li, Wei}, editortype = {director}, title = {Water}, date = {2001}}
      @book{b, editor = {Li, Wei}, editortype = {compiler}, editora = {Moss, Kim},
        editorb = {Bos, An}, editorbtype = {redactor}, title = {Aa}, date = {2001}}
      @book{c, author = {Moss, Kim and Bos, An}, title = {Bb}, date = {2001}}";

    let pdf = cite(file, "@a, @b, @c");

    pdf.assert_contains("(Water 2001), (Moss and Bos 2001a), (Moss and Bos 2001b)");
    assert!(
        entries(&pdf)[2].starts_with("Water"),
        "{:#?}",
        entries(&pdf)
    );
}

#[test]
fn a_title_keeps_its_three_dots_and_question_mark() {
    let file = "@book{a, title = {Wait...}, date = {2001}}
      @article{b, author = {Moss, Kim}, title = {Tt}, journaltitle = {Who Cares?}, date = {2001},
        url = {https://example.org}}";

    let pdf = cite(file, "@a, @b");

    pdf.assert_contains("Wait... 2001.");
    pdf.assert_contains("Who Cares? https:");
}

#[test]
fn a_series_and_a_collection_give_the_name_that_typst_prints() {
    let file = "@online{a, series = {Studies}, organization = {Raad}, title = {Aa}, date = {2001}}
      @online{b, organization = {Studies}, title = {Bb}, date = {2001}}
      @collection{parent, title = {Parent}, publisher = {Sage}, date = {2001}}
      @article{c, journal = {Raad}, title = {Cc}, crossref = {parent}}
      @online{d, organization = {Raad}, title = {Dd}, date = {2001}}";

    let pdf = cite(file, "@a, @b, @c, @d");

    pdf.assert_contains("(Studies 2001a), (Studies 2001b), (Raad 2001a), (Raad 2001b)");
}

#[test]
fn the_title_of_an_issue_is_the_title_of_proceedings() {
    let file = "@proceedings{a, title = {Zuid}, issuetitle = {Akkers}, date = {2001}}
      @book{b, title = {Boeren}, date = {2001}}
      @proceedings{c, title = {Dorpen}, issuetitle = {}, date = {2001}}";

    let pdf = cite(file, "@a, @b, @c");

    let titles: Vec<_> = entries(&pdf)
        .iter()
        .map(|entry| entry.replace(" 2001.", ""))
        .collect();
    assert_eq!(titles, ["Akkers.", "Boeren.", "Dorpen."]);
}

/// Typst doesn't pass on the title of the encyclopedia. As a chapter, the entry
/// is complete.
#[test]
fn an_entry_in_an_encyclopedia_has_its_title_in_quotation_marks() {
    let rest = "title = {Water}, booktitle = {Lexicon}, publisher = {Sage}, date = {2001}";
    let file =
        format!("@inreference{{a, {rest}}} @incollection{{b, author = {{Moss, Kim}}, {rest}}}");

    let pdf = cite(&file, "@a, @b");

    pdf.assert_contains("(“Water” 2001), (Moss 2001)");
    let expected = [
        "Moss, Kim. 2001. “Water.” In Lexicon. Sage.",
        "“Water.” 2001. Sage.",
    ];
    assert_eq!(entries(&pdf), expected);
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

/// Exports from Google Scholar and Zotero have these fields too.
#[test]
fn articles_and_theses_leave_out_the_publisher_and_place() {
    let rest = "publisher = {Wiley}, location = {Hoboken}, date = {1991-02-03}";
    let file = format!(
        "@article{{a, author = {{Aa, B.}}, title = {{Culture}}, journal = {{Etnofoor}}, volume = 18, number = 1,
           pages = {{1--9}}, {rest}}}
         @article{{b, author = {{Bb, B.}}, title = {{Births}}, journal = {{The Guardian}}, {rest}}}
         @article{{c, author = {{Cc, B.}}, title = {{Issue}}, journal = {{Etnofoor}}, number = 2, {rest}}}
         @phdthesis{{d, author = {{Dd, B.}}, title = {{Roads}}, school = {{Leiden University}},
           address = {{Leiden}}, publisher = {{Sage}}, year = 1991}}
         @thesis{{e, author = {{Ee, B.}}, title = {{Rails}}, type = {{Master's thesis}},
           institution = {{Raad}}, location = {{Zeist}}, date = {{1991}}}}
         @book{{f, author = {{Ff, B.}}, title = {{Book}}, {rest}}}"
    );

    let pdf = cite(&file, "@a @b @c @d @e @f");

    let expected = [
        "Aa, B. 1991. “Culture.” Etnofoor 18(1): 1–9.",
        "Bb, B. 1991. “Births.” The Guardian, February 3.",
        "Cc, B. 1991. “Issue.” Etnofoor, no. 2 (February 3).",
        "Dd, B. 1991. “Roads.” Doctoral dissertation, Leiden University.",
        "Ee, B. 1991. “Rails.” Master’s thesis, Raad.",
        "Ff, B. 1991. Book. Hoboken: Wiley.",
    ];
    assert_eq!(entries(&pdf), expected);
}

#[test]
fn articles_and_theses_in_a_yaml_file_leave_them_out_too() {
    let rest = "date: 1991\n  publisher: { name: Wiley, location: Hoboken }";
    let parent = "publisher: { name: Wiley, location: Hoboken }";
    let file = format!(
        "a:\n  type: article\n  author: 'Aa, B.'\n  title: Culture\n  {rest}
  parent: {{ type: periodical, title: Etnofoor, volume: 18, {parent} }}
b:\n  type: article\n  author: 'Bb, B.'\n  title: Births\n  {rest}
  parent: {{ type: newspaper, title: The Guardian, {parent} }}
c:\n  type: article\n  author: 'Cc, B.'\n  title: Alone\n  {rest}
d:\n  type: thesis\n  author: 'Dd, B.'\n  title: Roads\n  genre: PhD diss.\n  organization: Raad\n  {rest}
e:\n  type: thesis\n  author: 'Ee, B.'\n  title: Rails\n  genre: PhD diss.\n  {rest}\n"
    );

    let pdf = Project::new().file("references.yml", &file).render(
        "lang: \"en\"",
        "@a @b @c @d @e\n\n#bibliography(read(\"references.yml\", encoding: none))",
    );

    let expected = [
        "Aa, B. 1991. “Culture.” Etnofoor 18.",
        "Bb, B. 1991. “Births.” The Guardian.",
        "Cc, B. 1991. “Alone.”",
        "Dd, B. 1991. “Roads.” PhD diss., Raad.",
        // Without another name the publisher is the university
        "Ee, B. 1991. “Rails.” PhD diss., Wiley.",
    ];
    assert_eq!(entries(&pdf), expected);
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
    assert_eq!(entries(&pdf), expected);
}

#[test]
fn a_percent_sign_in_a_value_does_not_hide_the_rest_of_the_line() {
    let file = "@book{a, author = {Moss, Kim}, title = {Half, 50% {of} it}, date = {2001}} \
        @book{b, author = {Moss, Kim}, title = {Best}, date = {2001}}";

    let pdf = cite(file, "@a, @b");

    pdf.assert_contains("(Moss 2001b), (Moss 2001a)");
    pdf.assert_contains("Half, 50% of it.");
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
