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
        let text = self.text();
        let expected: Vec<_> = expected.split_whitespace().collect();
        let expected = expected.join(" ");
        text.char_indices()
            .any(|(start, _)| starts_with(&text[start..], &expected))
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

    /// Whether `unwanted` is nowhere in the text, also with other white space.
    pub fn lacks(&self, unwanted: &str) -> bool {
        let squeeze = |text: &str| text.split_whitespace().collect::<String>();
        !squeeze(&self.text()).contains(&squeeze(unwanted))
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

/// Whether `text` starts with `expected`. A line break in `text` stands for a
/// space, or for nothing after a hyphen or a dash and inside a URL.
fn starts_with(text: &str, expected: &str) -> bool {
    let mut text = text.chars().peekable();
    let mut word = String::new();
    for letter in expected.chars() {
        let can_break = word.ends_with(['-', '–', '—']) || word.starts_with("http");
        if letter == ' ' {
            word.clear();
            if text.next_if_eq(&'\n').is_some() {
                continue;
            }
        } else {
            word.push(letter);
            if can_break {
                text.next_if_eq(&'\n');
            }
        }
        if text.next() != Some(letter) {
            return false;
        }
    }
    true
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A word as `pdftotext -bbox` prints it, 10 points high.
    fn word(left: f64, right: f64, bottom: f64, text: &str) -> String {
        let top = bottom - 10.0;
        format!(
            "    <word xMin=\"{left}\" yMin=\"{top}\" xMax=\"{right}\" yMax=\"{bottom}\">{text}</word>\n"
        )
    }

    fn texts(xml: &str) -> Vec<String> {
        let (_, lines) = parse_boxes(xml);
        lines.into_iter().map(|line| line.text).collect()
    }

    const PAGE: &str = "  <page width=\"595.3\" height=\"841.9\">\n";

    #[test]
    fn words_next_to_each_other_form_one_line() {
        let xml = [
            PAGE,
            &word(72.0, 90.0, 80.0, "Een"),
            &word(93.0, 120.0, 80.0, "regel"),
        ]
        .concat();

        let (pages, lines) = parse_boxes(&xml);

        assert_eq!(pages, [(595.3, 841.9)]);
        let line = Line {
            page: 1,
            left: 72.0,
            right: 120.0,
            top: 70.0,
            bottom: 80.0,
            text: "Een regel".into(),
        };
        assert_eq!(lines, [line]);
    }

    #[test]
    fn a_word_further_down_starts_a_new_line() {
        let xml = [
            PAGE,
            &word(72.0, 90.0, 80.0, "Een"),
            &word(93.0, 120.0, 100.7, "Twee"),
        ]
        .concat();

        assert_eq!(texts(&xml), ["Een", "Twee"]);
    }

    #[test]
    fn a_word_to_the_left_starts_a_new_line() {
        let xml = [
            PAGE,
            &word(300.0, 320.0, 80.0, "Een"),
            &word(72.0, 90.0, 80.0, "Twee"),
        ]
        .concat();

        assert_eq!(texts(&xml), ["Een", "Twee"]);
    }

    #[test]
    fn a_line_ends_at_the_end_of_the_page() {
        let xml = [
            PAGE,
            &word(72.0, 90.0, 80.0, "Een"),
            PAGE,
            &word(93.0, 120.0, 80.0, "Twee"),
        ]
        .concat();

        let (pages, lines) = parse_boxes(&xml);

        assert_eq!(pages.len(), 2);
        let places: Vec<_> = lines.iter().map(|l| (l.page, l.text.as_str())).collect();
        assert_eq!(places, [(1, "Een"), (2, "Twee")]);
    }

    #[test]
    fn a_word_in_a_smaller_font_stays_on_its_line() {
        let xml = [
            PAGE,
            &word(72.0, 90.0, 80.0, "Een"),
            &word(93.0, 120.0, 78.5, "klein"),
        ]
        .concat();

        assert_eq!(texts(&xml), ["Een klein"]);
    }

    #[test]
    fn escaped_characters_are_read_once() {
        let escaped = "&lt;b&gt; &amp;lt; &quot;a&quot; &#39;b&apos;";

        assert_eq!(unescape(escaped), "<b> &lt; \"a\" 'b'");
    }

    #[test]
    fn fonts_have_their_size_and_name() {
        let xml = "<fontspec id=\"0\" size=\"12\" family=\"ABCDEF+TeXGyreTermes\" color=\"#000000\"/>\n\
                   <fontspec id=\"1\" size=\"8\" family=\"LiberationSerif\" color=\"#000000\"/>\n\
                   <text font=\"0\">a</text>\n<text font=\"1\">b</text>";

        let named = name_fonts(xml);

        assert!(
            named.contains("<text font=\"12 TeXGyreTermes\">a</text>"),
            "{named}"
        );
        assert!(
            named.contains("<text font=\"8 LiberationSerif\">b</text>"),
            "{named}"
        );
    }

    fn pdf_with(lines: &[&str]) -> Pdf {
        let line = |text: &&str| Line {
            page: 1,
            left: 72.0,
            right: 500.0,
            top: 70.0,
            bottom: 80.0,
            text: (*text).into(),
        };
        Pdf {
            pages: vec![(595.3, 841.9)],
            lines: lines.iter().map(line).collect(),
            markup: String::new(),
        }
    }

    #[test]
    fn a_line_can_end_at_a_space_after_a_hyphen_or_inside_a_url() {
        for (lines, expected) in [
            (["Moss, Kim.", "2011. Water."], "Kim. 2011."),
            (["The Traveller-", "Gypsies."], "Traveller-Gypsies."),
            (["(Okely 1983, 80–", "86)"], "1983, 80–86)"),
            (
                ["See https://example.org/", "a/b. End."],
                "https://example.org/a/b. End.",
            ),
        ] {
            assert!(pdf_with(&lines).contains(expected), "{expected}");
        }
    }

    #[test]
    fn a_missing_or_extra_space_is_seen() {
        let accepted: Vec<_> = [
            ("(M.L. King 1967)", "(M. L. King 1967)"),
            ("(M. L. King 1967)", "(M.L. King 1967)"),
            ("(Moss 2011 )", "(Moss 2011)"),
            ("(Moss 2011)(Hof 2012)", "(Moss 2011) (Hof 2012)"),
        ]
        .into_iter()
        .filter(|(text, expected)| pdf_with(&[text]).contains(expected))
        .collect();

        assert_eq!(accepted, []);
    }

    #[test]
    fn a_line_break_elsewhere_stands_for_a_space() {
        for (lines, expected) in [
            (["(Moss 2011)", "(Hof 2012)"], "(Moss 2011)(Hof 2012)"),
            (["https://example.org. Moss", "2011"], "Moss2011"),
        ] {
            assert!(!pdf_with(&lines).contains(expected), "{expected}");
        }
    }

    #[test]
    fn spaces_do_not_hide_unwanted_text() {
        for (lines, unwanted) in [
            (["Then?!", "."], "Then?!."),
            (["Then?! .", "End"], "Then?!."),
            (["See example.", "org"], "example.org"),
        ] {
            assert!(!pdf_with(&lines).lacks(unwanted), "{lines:?}");
        }
        assert!(pdf_with(&["Then?!"]).lacks("Then?!."));
    }

    #[test]
    fn an_entry_continues_on_indented_lines_and_the_next_page() {
        let line = |page, left, top, text: &str| Line {
            page,
            left,
            right: 500.0,
            top,
            bottom: top + 10.0,
            text: text.into(),
        };
        let pdf = Pdf {
            pages: vec![(595.3, 841.9); 3],
            lines: vec![
                line(1, 72.0, 70.0, "Bibliography"),
                line(2, 72.0, 70.0, "Tekst"),
                line(2, 72.0, 100.0, "Bibliography"),
                line(2, 72.0, 120.0, "Aa. 2001."),
                line(2, 90.0, 140.0, "Een."),
                line(2, 297.0, 780.0, "2"),
                line(3, 90.0, 70.0, "Q: P."),
                line(3, 72.0, 90.0, "Bb. 2002."),
            ],
            markup: String::new(),
        };

        assert_eq!(pdf.entries(), ["Aa. 2001. Een. Q: P.", "Bb. 2002."]);
        assert!(pdf.entries_after("Bibliografie").is_empty());
    }
}
