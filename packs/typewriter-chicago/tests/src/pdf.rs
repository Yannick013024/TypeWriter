//! Reads text, positions and styles from a PDF with Poppler.

use std::path::Path;
use std::process::Command;

/// One line of text. Positions are in points from the top left of the page.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// The page, counted from 1.
    pub page: usize,
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
    pub text: String,
}

/// The contents of a compiled document.
pub struct Pdf {
    /// The width and height of each page.
    pub pages: Vec<(f64, f64)>,
    pub lines: Vec<Line>,
    /// The text with `<b>` and `<i>` around bold and italic parts, and the
    /// font of every part.
    pub markup: String,
}

impl Pdf {
    pub fn read(path: &Path) -> Self {
        let (pages, lines) = parse_boxes(&poppler("pdftotext", &["-bbox"], path));
        Self {
            pages,
            lines,
            markup: name_fonts(&unescape(&poppler(
                "pdftohtml",
                &["-xml", "-i", "-zoom", "1", "-stdout"],
                path,
            ))),
        }
    }

    /// The first line that contains `text`.
    pub fn line(&self, text: &str) -> &Line {
        self.lines
            .iter()
            .find(|line| line.text.contains(text))
            .unwrap_or_else(|| panic!("no line with {text:?} in:\n{}", self.text()))
    }

    /// The lines of one page.
    pub fn page(&self, page: usize) -> Vec<&Line> {
        self.lines.iter().filter(|line| line.page == page).collect()
    }

    /// The lines of one page without the page number in the bottom margin.
    pub fn body(&self, page: usize) -> Vec<&Line> {
        let mut lines = self.page(page);
        lines.retain(|line| line.bottom < self.pages[page - 1].1 - 70.0);
        lines
    }

    /// Whether the text contains `expected`, wherever the lines break.
    pub fn contains(&self, expected: &str) -> bool {
        let squeeze = |text: &str| text.split_whitespace().collect::<String>();
        squeeze(&self.text()).contains(&squeeze(expected))
    }

    /// Fails unless the text contains `expected`, wherever the lines break.
    #[track_caller]
    pub fn assert_contains(&self, expected: &str) {
        assert!(
            self.contains(expected),
            "expected {expected:?} in:\n{}",
            self.text()
        );
    }

    /// The entries of an English bibliography, without the space of its line
    /// breaks.
    pub fn entries(&self) -> Vec<String> {
        self.entries_after("Bibliography")
    }

    /// The entries of the bibliography with this heading.
    pub fn entries_after(&self, heading: &str) -> Vec<String> {
        let lines = (2..=self.pages.len()).flat_map(|page| self.body(page));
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

    /// All text, one line per line.
    pub fn text(&self) -> String {
        let lines: Vec<_> = self.lines.iter().map(|line| line.text.as_str()).collect();
        lines.join("\n")
    }
}

/// Fails unless two measures are equal, apart from rounding.
#[track_caller]
pub fn assert_close(found: f64, expected: f64) {
    assert!(
        (found - expected).abs() < 0.1,
        "found {found} instead of {expected}"
    );
}

fn poppler(tool: &str, arguments: &[&str], path: &Path) -> String {
    let mut command = Command::new(tool);
    command.args(arguments).arg(path);
    if tool == "pdftotext" {
        command.arg("-");
    }
    let output = command.output().unwrap();
    assert!(output.status.success(), "{tool} failed on {path:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn parse_boxes(xml: &str) -> (Vec<(f64, f64)>, Vec<Line>) {
    let mut pages = Vec::new();
    let mut lines: Vec<Line> = Vec::new();
    for row in xml.lines().map(str::trim) {
        if row.starts_with("<page ") {
            pages.push((number(row, "width"), number(row, "height")));
        } else if row.starts_with("<word ") {
            let start = row.find('>').unwrap() + 1;
            let word = Line {
                page: pages.len(),
                left: number(row, "xMin"),
                right: number(row, "xMax"),
                top: number(row, "yMin"),
                bottom: number(row, "yMax"),
                text: unescape(row[start..].trim_end_matches("</word>")),
            };
            match lines.last_mut() {
                Some(line) if continues(line, &word) => {
                    line.right = word.right;
                    line.text = format!("{} {}", line.text, word.text);
                }
                _ => lines.push(word),
            }
        }
    }
    (pages, lines)
}

fn continues(line: &Line, word: &Line) -> bool {
    line.page == word.page && (line.bottom - word.bottom).abs() < 2.0 && word.left > line.right
}

/// Poppler numbers the fonts; this puts the size and the name in their place,
/// such as `font="12 TeXGyreTermes"`.
fn name_fonts(xml: &str) -> String {
    let mut named = xml.to_owned();
    for row in xml.lines().filter(|row| row.contains("<fontspec ")) {
        let family = attribute(row, "family");
        let name = family.split('+').next_back().unwrap();
        let font = format!("font=\"{} {name}\"", attribute(row, "size"));
        named = named.replace(&format!("font=\"{}\"", attribute(row, "id")), &font);
    }
    named
}

fn number(row: &str, name: &str) -> f64 {
    attribute(row, name).parse().unwrap()
}

fn attribute<'a>(row: &'a str, name: &str) -> &'a str {
    let start = row.find(&format!("{name}=\"")).unwrap() + name.len() + 2;
    let end = start + row[start..].find('"').unwrap();
    &row[start..end]
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&#160;", " ")
        .replace("&amp;", "&")
}
