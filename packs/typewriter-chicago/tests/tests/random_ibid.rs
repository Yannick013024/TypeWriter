//! Compares "ibid." with a second, simple version of its rules, for many random
//! series of citations (P1.3).
//!
//! `Series` types a random text and works out at the same time what must be
//! printed. Its rules are those of the specification and the conformance checklist
//! (C-06, choice 2, deviations 4 and 7). They were written without looking at the
//! code of the pack. Those for names and for neighbours of names and invisible
//! citations were corrected after seeing what the pack prints.

use std::ops::Range;
use std::thread;

use typewriter_chicago_tests::Project;

/// Two works differ only in the letter after the year, so that a mix-up of those
/// is noticed too.
const ENTRIES: &str = "@book{markets, author = {Okely, Judith}, date = {1983}, title = {Markets}}
@book{gypsies, author = {Okely, Judith}, date = {1983}, title = {Gypsies}}
@book{moss, author = {Moss, Kim}, date = {2011}, title = {Water}}
@article{paper, title = {Births}, journaltitle = {The Guardian}, date = {2016-08-25}}
@book{start, author = {Bos, An}, date = {1900}, title = {Start}}";

/// The key, name and year of the works in a series.
const WORKS: [(&str, &str, &str); 4] = [
    ("markets", "Okely", "1983b"),
    ("gypsies", "Okely", "1983a"),
    ("moss", "Moss", "2011"),
    ("paper", "The Guardian", "2016"),
];

#[derive(Clone, Copy, PartialEq)]
enum Form {
    Normal,
    Prose,
    Year,
    Author,
    Invisible,
}

/// What the writer types, and what must be printed.
type Text = (String, String);

struct Series {
    random: u64,
    /// The work that "ibid." would point to now.
    previous: Option<usize>,
    /// The last number of a word or page. Every one is different.
    number: usize,
    /// The printed footnotes, which come below the text.
    notes: Vec<String>,
}

impl Series {
    /// The text of the series with this seed.
    fn text(seed: usize) -> Text {
        let mut series = Self {
            random: seed as u64,
            previous: None,
            number: 0,
            notes: Vec::new(),
        };
        // Another work first, so that the series before has no influence
        let mut source = "Start @start.".to_string();
        let mut printed = "Start (Bos 1900).".to_string();
        for _ in 0..3 + series.pick(4) {
            let (typed, shown) = series.block();
            source += &format!("\n\n{typed}");
            printed += &format!(" {shown}");
        }
        for (index, note) in series.notes.iter().enumerate() {
            printed += &format!(" {} {note}", index + 1);
        }
        (source, printed)
    }

    /// A random number below `end`, the same on every computer (SplitMix64).
    fn pick(&mut self, end: usize) -> usize {
        self.random = self.random.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.random;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    fn next_number(&mut self) -> usize {
        self.number += 1;
        self.number
    }

    /// A paragraph, list item, heading or block quotation.
    fn block(&mut self) -> Text {
        let kind = self.pick(10);
        // Here only the end of a paragraph separates the citations
        if kind == 0 {
            return self.citations();
        }
        let (typed, shown) = self.sentence(0);
        match kind {
            1 => (format!("- {typed}"), format!("• {shown}")),
            2 => {
                let number = 1 + self.pick(9);
                (format!("{number}. {typed}"), format!("{number}. {shown}"))
            }
            3 => (format!("= {typed}"), shown),
            4 => (format!("#quote(block: true)[{typed}]"), shown),
            5 => {
                let (from, shown_from) = self.source_of_quotation();
                (
                    format!("#quote(block: true, attribution: [{from}])[{typed}]"),
                    format!("{shown} {shown_from}"),
                )
            }
            _ => (typed, shown),
        }
    }

    /// Words with citations and other elements in between. `depth` counts the
    /// elements around it; at 2 there are only citations. It never starts or ends with
    /// a citation, because next to one outside the element the pack has the
    /// exceptions of deviation 6.
    fn sentence(&mut self, depth: usize) -> Text {
        let mut source = format!("w{}", self.next_number());
        let mut printed = source.clone();
        for _ in 0..1 + self.pick(3) {
            let (typed, shown) = if depth < 2 && self.pick(3) == 0 {
                self.element(depth)
            } else {
                self.citations()
            };
            let word = self.next_number();
            source += &format!(" {typed} w{word}");
            printed += &format!(" {shown} w{word}");
        }
        (source, printed)
    }

    /// An element within a sentence.
    fn element(&mut self, depth: usize) -> Text {
        let kind = self.pick(6);
        if kind == 0 {
            // The template can't read this, so this citation and the next are complete
            self.previous = None;
            let work = self.pick(WORKS.len());
            let (typed, shown) = self.citation(work, Form::Normal, true);
            self.previous = None;
            return (format!("#context [{typed}]"), format!("({shown})"));
        }
        // Only emphasis has other elements inside
        let (typed, shown) = self.sentence(if kind < 3 { depth + 1 } else { 2 });
        match kind {
            1 => (format!("#emph[{typed}]"), shown),
            2 => (format!("#strong[{typed}]"), shown),
            3 => (format!("#quote[{typed}]"), format!("‘{shown}’")),
            4 => {
                let (from, shown_from) = self.source_of_quotation();
                (
                    format!("#quote(attribution: [{from}])[{typed}]"),
                    format!("‘{shown}’ {shown_from}"),
                )
            }
            _ => {
                self.notes.push(shown);
                (format!("#footnote[{typed}]"), self.notes.len().to_string())
            }
        }
    }

    /// The citation after a quotation. Here a year has parentheses too.
    fn source_of_quotation(&mut self) -> Text {
        let work = self.pick(WORKS.len());
        let form = [Form::Normal, Form::Prose, Form::Year][self.pick(3)];
        let (typed, shown) = self.citation(work, form, true);
        if form == Form::Prose {
            (typed, shown)
        } else {
            (typed, format!("({shown})"))
        }
    }

    /// One citation, or a few next to each other. Those are all complete, also next
    /// to only a name or an invisible citation.
    fn citations(&mut self) -> Text {
        use Form::{Author, Invisible, Normal, Prose, Year};
        if self.pick(4) > 0 {
            let work = self.pick(WORKS.len());
            let form = [
                Normal, Normal, Normal, Prose, Prose, Year, Author, Invisible,
            ][self.pick(8)];
            let (typed, shown) = self.citation(work, form, true);
            return match form {
                Normal => (typed, format!("({shown})")),
                _ => (typed, shown),
            };
        }

        let mut source = Vec::new();
        let mut printed: Vec<String> = Vec::new();
        let mut after_normal = false;
        for _ in 0..2 + self.pick(2) {
            let work = self.pick(WORKS.len());
            let form = [Normal, Normal, Prose, Author, Invisible][self.pick(5)];
            let (typed, shown) = self.citation(work, form, false);
            source.push(typed);
            if form == Invisible {
                continue;
            }
            // Normal ones share their parentheses: "(Okely 1983a; Moss 2011)"
            if form == Normal && after_normal {
                let shared = printed.pop().unwrap();
                printed.push(format!("{}; {shown})", shared.trim_end_matches(')')));
            } else if form == Normal {
                printed.push(format!("({shown})"));
            } else {
                printed.push(shown);
            }
            after_normal = form == Normal;
        }
        (source.join(" "), printed.join(" "))
    }

    /// A citation with or without a page. A normal one is printed without its
    /// parentheses. This has the rules of "ibid.".
    fn citation(&mut self, work: usize, form: Form, alone: bool) -> Text {
        let page = (self.pick(2) == 0).then(|| self.next_number());
        let repeats = alone && self.previous == Some(work);
        self.previous = match form {
            // The source that it stands for is typed by hand
            Form::Invisible => None,
            // No citation to point to, but the name of another work comes in between
            Form::Author => self.previous.filter(|previous| *previous == work),
            _ => alone.then_some(work),
        };

        let (key, name, year) = WORKS[work];
        let pages = page.map_or(String::new(), |page| format!(", {page}"));
        // A year without a page can be part of the sentence
        let is_ibid = repeats && (form != Form::Year || page.is_some());
        let year = if is_ibid { "ibid." } else { year };
        let cite = |form: &str| match page {
            Some(page) => format!("#cite(<{key}>, form: \"{form}\", supplement: [{page}])"),
            None => format!("#cite(<{key}>, form: \"{form}\")"),
        };
        match form {
            Form::Normal => (
                page.map_or(format!("@{key}"), |page| format!("@{key}[{page}]")),
                if is_ibid {
                    format!("ibid.{pages}")
                } else {
                    format!("{name} {year}{pages}")
                },
            ),
            Form::Prose => (cite("prose"), format!("{name} ({year}{pages})")),
            Form::Year => (cite("year"), format!("{year}{pages}")),
            Form::Author => (cite("author"), name.to_string()),
            Form::Invisible => (format!("#cite(<{key}>, form: none)"), String::new()),
        }
    }
}

/// The printed text of the series with these seeds, or the messages of Typst.
fn print(seeds: Range<usize>) -> Result<Vec<String>, String> {
    // Every series has a page of its own, large enough for all its lines
    let mut body = "#set page(width: 100cm, height: 100cm)\n".to_string();
    for seed in seeds.clone() {
        let (source, _) = Series::text(seed);
        body += &format!("#counter(footnote).update(0)\n{source}\n\n#pagebreak()\n");
    }
    // The letters in 1983a and 1983b need both works, also for a single series
    body += "@markets @gypsies\n\n";
    body += "#bibliography(read(\"references.bib\", encoding: none))";
    let pdf = Project::new()
        .file("references.bib", ENTRIES)
        .try_render("", &body)?;

    let text = |page| {
        let lines: Vec<_> = pdf.body(page).iter().map(|line| &*line.text).collect();
        lines.join(" ")
    };
    // The title is on page 1
    Ok((2..).take(seeds.len()).map(text).collect())
}

/// Compiles the series with these seeds and compares every one.
fn check(seeds: Range<usize>) {
    let together = print(seeds.clone());
    let error = together.as_ref().err().cloned();
    // One by one if Typst stops, to find out at which series
    let printed = together.unwrap_or_else(|_| {
        let one_by_one = seeds.clone().map(|seed| print(seed..seed + 1));
        one_by_one
            .map(|printed| printed.map_or_else(|messages| messages, |texts| texts.concat()))
            .collect()
    });

    let mut failures = Vec::new();
    for (seed, actual) in seeds.zip(printed) {
        let (source, expected) = Series::text(seed);
        let expected = expected.split_whitespace().collect::<Vec<_>>().join(" ");
        if expected != actual {
            failures.push((source, seed, expected, actual));
        }
    }
    // The shortest one is the easiest to turn into a test of its own
    if let Some((source, seed, expected, actual)) =
        failures.iter().min_by_key(|(source, ..)| source.len())
    {
        panic!(
            "{} series differ, such as seed {seed}:\n{source}\n\nexpected: {expected}\n\n\
             actual: {actual}",
            failures.len()
        );
    }
    if let Some(error) = error {
        panic!("only together these series give: {error}");
    }
}

#[test]
fn random_series_of_citations_follow_the_rules() {
    // A few documents at the same time are faster than one
    thread::scope(|scope| {
        for first in (0..360).step_by(60) {
            scope.spawn(move || check(first..first + 60));
        }
    });
}
