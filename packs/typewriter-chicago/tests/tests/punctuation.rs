//! Quotation marks, full stops and other marks in entries (P1.3).

use typewriter_chicago_tests::samples::KELLY;
use typewriter_chicago_tests::{cite, cite_with};

#[test]
fn a_question_mark_replaces_the_full_stop_of_a_title() {
    let entry = "@incollection{why, author = {Moss, Kim}, date = {2010}, title = {Why Walk?},
      booktitle = {Moving}, publisher = {Sage}, location = {London}}";

    cite(entry, "@why").assert_contains("Moss, Kim. 2010. “Why Walk?” In Moving. London: Sage.");
    let book = entry.replace("incollection", "book");
    cite(&book, "@why").assert_contains("Moss, Kim. 2010. Why Walk? London: Sage.");
}

#[test]
fn page_ranges_have_a_dash_in_dutch_too() {
    cite_with("", KELLY, "@kelly").assert_contains("Walton, 67–83.");
}

#[test]
fn a_title_with_its_own_full_stop_gets_no_second_one() {
    let entry = "@incollection{etc, author = {Moss, Kim}, date = {2010}, title = {Paths etc.},
      booktitle = {Moving}, publisher = {Sage}, location = {London}}";

    cite(entry, "@etc").assert_contains("“Paths etc.” In Moving.");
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
    // Poppler puts a raised number on a line of its own
    let raised = "“The 𝑎\n2\nRule.” 2001.";
    assert!(pdf.text().contains(raised), "{}", pdf.text());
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
fn italics_in_a_title_that_takes_the_place_of_a_name_become_upright() {
    let file = "@book{a, title = {On \\emph{Water}}, date = {2001}}";

    let pdf = cite(file, "@a");

    pdf.assert_contains("On Water. 2001.");
    // The PDF has the italic and the upright part as separate pieces
    assert_eq!(pdf.markup.matches("<i>On").count(), 2, "{}", pdf.markup);
    assert!(!pdf.markup.contains("<i>Water"), "{}", pdf.markup);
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
