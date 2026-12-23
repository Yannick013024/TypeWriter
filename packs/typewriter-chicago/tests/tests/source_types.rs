//! Every type of source, in the text and in the bibliography (P1.3).

use typewriter_chicago_tests::samples::{KELLY, KONING};
use typewriter_chicago_tests::{Project, cite, cite_with, cite_yaml};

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

#[test]
fn the_note_of_a_book_follows_the_publisher() {
    let entry = "@book{argonauts, author = {Malinowski, Bronislaw}, date = {1989},
      title = {Argonauts of the Western Pacific}, publisher = {Routledge},
      location = {London}, note = {(1922)}}";

    cite(entry, "@argonauts").assert_contains("Pacific. London: Routledge. (1922).");
}

#[test]
fn the_bibliography_lists_only_cited_works() {
    let pdf = cite(KONING, "@moss and @jansen");

    assert_eq!(
        pdf.entries(),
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
fn only_an_editor_with_the_role_of_editor_takes_the_place_of_the_author() {
    let file =
        "@book{a, editor = {Li, Wei}, editortype = {director}, title = {Water}, date = {2001}}
      @book{b, editor = {Li, Wei}, editortype = {compiler}, editora = {Moss, Kim},
        editorb = {Bos, An}, editorbtype = {redactor}, title = {Aa}, date = {2001}}
      @book{c, author = {Moss, Kim and Bos, An}, title = {Bb}, date = {2001}}";

    let pdf = cite(file, "@a, @b, @c");

    pdf.assert_contains("(Water 2001), (Moss and Bos 2001a), (Moss and Bos 2001b)");
    assert!(
        pdf.entries()[2].starts_with("Water"),
        "{:#?}",
        pdf.entries()
    );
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

    let titles: Vec<_> = pdf
        .entries()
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
    assert_eq!(pdf.entries(), expected);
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
    assert_eq!(pdf.entries(), expected);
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
    assert_eq!(pdf.entries(), expected);
}

/// The template marks "'t" after a comma as a prefix, also outside names.
/// `assert_contains` ignores spaces, so this compares whole entries.
#[test]
fn a_comma_before_t_keeps_its_space_in_every_field() {
    let file = "@book{book, author = {Moss, Kim}, title = {Een dag, in 't bos, met kinderen},
        date = {2001}, location = {Leiden}, publisher = {Smit, 't Hert, Zoon},
        note = {Lezing, in 't Engels, in Utrecht}}
      @article{article, author = {Moss, Kim}, title = {Water}, date = {2002},
        journaltitle = {Land, 't Zand, Lucht}}
      @book{title, title = {Een nacht, in 't bos, alleen}, date = {2003}}";

    let pdf = cite(file, "@title, @book, @article");

    let expected = [
        "Moss, Kim. 2001. Een dag, in ’t bos, met kinderen. Leiden: Smit, ’t Hert, Zoon. \
         Lezing, in ’t Engels, in Utrecht.",
        "———. 2002. “Water.” Land, ’t Zand, Lucht.",
        "Een nacht, in ’t bos, alleen. 2003.",
    ];
    assert_eq!(pdf.entries(), expected);
    assert!(pdf.text().contains("(Een nacht, in ’t bos, alleen 2003)"));
}
