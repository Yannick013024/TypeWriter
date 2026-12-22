//! The template reads the bibliography file itself, for the letters, the order,
//! the initials and the dash. These tests compare that with what Typst prints,
//! for many combinations of kinds, names and dates (P1.3).

use std::collections::HashSet;

use typewriter_chicago_tests::Project;

const NAMES: [&str; 13] = [
    "author = {Moss, Kim}",
    "author = {Kim Moss}, editor = {Bos, An}",
    "author = {Moss, Dana and Bos, An}",
    "author = {De Koning, Bo and Anne de Koning and Li, Wei and Bos, An}",
    "author = {van 't Hof, Jan and others}",
    "author = \"{\\'A}lvarez Garc{\\'i}a, Juan\"",
    "author = {King, Jr., Martin}",
    "author = {{World Bank}}, translator = {Li, Wei}",
    "editor = {Moss, Kim}",
    "editor = {Li, Wei}, editortype = {director}, publisher = {World Bank}",
    "author = {}, translator = {Moss, Kim}",
    "publisher = {Sage and Zoon}",
    "crossref = {parent}",
];

const DATES: [&str; 8] = [
    "date = {2001}",
    "year = 2001",
    "date = {1999/2001}",
    "date = {2001-05-06}",
    "date = {200X}",
    "date = {}, year = {2001}, month = \"10~\" # jan",
    "date = {2001~}",
    "eventdate = {2001-05}, date = {2001/}",
];

const KINDS: [&str; 12] = [
    "book",
    "collection",
    "incollection",
    "inbook",
    "article",
    "inproceedings",
    "report",
    "thesis",
    "misc",
    "online",
    "unpublished",
    "manual",
];

/// All combinations of a kind and names in the .bib format. The dates take turns.
fn bib() -> (String, usize) {
    let mut file = "@book{parent, author = {Moss, Kim}, editor = {Bos, An}, title = {Parent},
        publisher = {Sage}, date = {2001}}\n"
        .to_string();
    let mut count = 0;
    for kind in KINDS {
        for names in NAMES {
            let date = DATES[(count * 5 + count / 7) % DATES.len()];
            file += &format!(
                "@{kind}{{key{count}, {names}, title = {{Work{count}x}}, % {{ a comment\n {date},
                  journaltitle = {{Etnofoor}}, booktitle = {{Zuid}}, institution = {{Raad}}}} "
            );
            count += 1;
        }
    }
    (file, count)
}

/// The same for the YAML format of Typst.
fn yaml() -> (String, usize) {
    let names = [
        "author: 'Moss, Kim'",
        "author: ['Moss, Dana', 'Bos, An']",
        "author: [{ name: Koning, prefix: de, given-name: Anne }, 'De Koning, Bo', 'Li, Wei', 'Bos, An']",
        "author: ''\n  editor: 'Moss, Kim'",
        "author: 'van ''t Hof, Jan'",
        "author: { name: World Bank }",
        "affiliated: [{ role: translator, names: 'Moss, Kim' }]",
        "publisher: Sage",
        "organization: World Bank",
        "note: Niemand",
    ];
    let kinds = [
        "book",
        "chapter\n  parent: { title: Zuid, editor: 'Moss, Kim', date: 2001 }",
        "chapter\n  parent: { type: anthology, publisher: { name: Sage, location: London } }",
        "article\n  parent: { title: Etnofoor, issue: 2 }",
        "article\n  parent: [{ type: conference, title: Dag }, { type: proceedings, title: Zuid }]",
        "web",
        "misc\n  parent: { title: Dag, editor: 'Li, Wei' }",
        "report",
        "video",
    ];
    let dates = ["date: 2001", "date: 2001-05-06", "date: 2001-05"];
    let mut file = String::new();
    let mut count = 0;
    for kind in kinds {
        for names in names {
            let date = dates[count % dates.len()];
            file += &format!(
                "key{count}:\n  type: {kind}\n  {names}\n  title: Work{count}x\n  {date}\n"
            );
            count += 1;
        }
    }
    (file, count)
}

/// A name for comparing the order: without its accents, marks and capitals.
fn plain(name: &str) -> String {
    name.replace(['Á', 'á'], "a")
        .replace('í', "i")
        .chars()
        .filter(|letter| letter.is_alphanumeric() || *letter == ' ')
        .collect::<String>()
        .to_lowercase()
}

fn check(name: &str, (file, count): (String, usize), language: &str) {
    // On a page this large every citation and every entry has a line of its own
    let mut body = "#set page(width: 300cm, height: 300cm)\n".to_string();
    for number in 0..count {
        body += &format!("Cite{} @key{}\n\n", count - 1 - number, count - 1 - number);
    }
    body += &format!("#bibliography(read(\"{name}\", encoding: none))");
    let pdf = Project::new()
        .file(name, &file)
        .render(&format!("lang: \"{language}\""), &body);

    let text = pdf.text();
    for wrong in [
        "key", "..", " .", ". ,", ", ,", ",.", "()", "( ", "{", "\\", "others",
    ] {
        assert!(!text.contains(wrong), "{wrong:?} in {text}");
    }
    assert!(!text.contains(|letter| ('\u{E000}'..='\u{F8FF}').contains(&letter)));

    let lines: Vec<_> = (2..=pdf.pages.len())
        .flat_map(|page| pdf.body(page))
        .map(|line| line.text.clone())
        .collect();
    let citation = |number: usize| {
        let start = format!("Cite{number} (");
        let line = lines.iter().find(|line| line.starts_with(&start)).unwrap();
        line[start.len()..].trim_end_matches(')').to_string()
    };
    let entries = lines
        .iter()
        .filter(|line| !line.starts_with("Cite") && line.contains("Work"));
    let mut seen = HashSet::new();
    let mut heading = String::new();
    let mut before = (String::new(), String::new(), 0, String::new());
    let mut total = 0;
    for entry in entries {
        total += 1;
        let number = entry
            .split("Work")
            .nth(1)
            .unwrap()
            .split('x')
            .next()
            .unwrap();
        let citation = citation(number.parse().unwrap());
        assert!(seen.insert(citation.clone()), "({citation}) is not unique");

        // The year in the text is the one in the bibliography
        let (names, year) = citation.rsplit_once(' ').unwrap();
        let (start, _) = entry
            .split_once(&format!(" {year}."))
            .unwrap_or_else(|| panic!("no {year} in {entry}"));
        if !start.starts_with('—') {
            assert_ne!(start, heading, "no dash for {entry}");
            heading = start.to_string();
        }
        // The first name in the text is the one in the bibliography
        let surname = plain(heading.split([',', '.']).next().unwrap());
        assert!(plain(names).contains(&surname), "{citation} for {heading}");

        // After z comes aa
        let place = (surname, year[..4].to_string(), year.len(), year.to_string());
        assert!(before.0 <= place.0, "{before:?} before {entry}");
        assert!(
            !start.starts_with('—') || before <= place,
            "{before:?} before {entry}"
        );
        before = place;
    }
    assert_eq!(total, count);
}

#[test]
fn a_bib_file_is_read_as_it_is_printed() {
    check("references.bib", bib(), "en");
    check("references.bib", bib(), "nl");
}

#[test]
fn a_yaml_file_is_read_as_it_is_printed() {
    check("references.yml", yaml(), "en");
    check("references.yml", yaml(), "nl");
}
