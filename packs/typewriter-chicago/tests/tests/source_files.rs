//! Reading `.bib` and YAML files like Typst does (P1.3).

use typewriter_chicago_tests::{cite, cite_yaml};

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
    let entries = pdf.entries();
    let starts = [
        "“Aa", "“Dd", "Kok", "Los", "“Los", "Pot", "—", "—", "Wit", "—",
    ];
    assert_eq!(entries.len(), starts.len(), "{entries:#?}");
    for (entry, start) in entries.iter().zip(starts) {
        assert!(entry.starts_with(start), "{start} in {entries:#?}");
    }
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
    let entries = pdf.entries();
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
fn a_percent_sign_in_a_value_does_not_hide_the_rest_of_the_line() {
    let file = "@book{a, author = {Moss, Kim}, title = {Half, 50% {of} it}, date = {2001}} \
        @book{b, author = {Moss, Kim}, title = {Best}, date = {2001}}";

    let pdf = cite(file, "@a, @b");

    pdf.assert_contains("(Moss 2001b), (Moss 2001a)");
    pdf.assert_contains("Half, 50% of it.");
}
