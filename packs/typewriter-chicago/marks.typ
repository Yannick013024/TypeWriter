// Prints the parts of citations and entries that the style marks with invisible
// characters, because CSL can't express their punctuation.

#import "ibid.typ": page-range, with-dash
#import "punctuation.typ": curly, with-emphasis, with-stop
#import "sources.typ": repeated, shared-surnames, year-letters

/// Every mark is a pair of characters around its part:
///
/// | Mark     | What is between the characters                                    |
/// |----------|-------------------------------------------------------------------|
/// | `given`  | first name and prefix, in a citation                              |
/// | `family` | surname, in a citation                                            |
/// | `pages`  | pages, in a citation                                              |
/// | `year`   | key of the work, after the year; a letter takes its place         |
/// | `key`    | key of the work, before the names of an entry                     |
/// | `label`  | label after the names, such as ", ed."; one mark if there is none |
/// | `italic` | title of a book or journal, or a name that stands in for people   |
/// | `quoted` | title in quotation marks                                          |
/// | `words`  | other words from the bibliography file                            |
/// | `day`    | day of an article, empty if only the year is known                |
#let marks = (
  given: "\u{E000}\u{E001}",
  family: "\u{E002}\u{E003}",
  pages: "\u{E004}\u{E005}",
  year: "\u{E006}\u{E007}",
  key: "\u{E008}\u{E009}",
  label: "\u{E00A}\u{E00A}",
  italic: "\u{E00C}\u{E00D}",
  quoted: "\u{E010}\u{E011}",
  words: "\u{E012}\u{E013}",
  day: "\u{E014}\u{E015}",
)
#let any-mark = "[" + marks.values().join() + "]"
#let no-mark = "[^" + marks.values().join() + "]*"
/// Those around words, which can have a formula inside.
#let (word-starts, word-ends) = (0, 1).map(side => "[" + ("italic", "quoted", "words").map(name => marks.at(name).clusters().at(side)).join() + "]")

/// A pattern for the part with the mark `name`.
#let marked(name) = {
  let (start, end) = marks.at(name).clusters()
  start + "[^" + end + "]*" + end
}

/// `text` without marks.
#let unmarked(text) = text.replace(regex(any-mark), "")

/// Prints the names of an entry, or a 3-em dash for the keys in `repeated`.
#let names-in-entry(repeated, found) = {
  let (_, key, names, ..label) = found.text.split(regex("[" + marks.key + marks.label + "]"))
  let is-italic = names.starts-with(marks.italic.first()) and key not in repeated
  let start = if key in repeated { "———" } else { curly(unmarked(names).replace(regex("(and|en) others$"), "et al.")) }
  // The label, such as ", red.", and the full stop after it
  let rest = label.join()
  if names.starts-with("“" + marks.quoted.first()) and key not in repeated {
    let title = curly(unmarked(names).trim(regex("[“”]"), repeat: false), nested: true)
    return with-emphasis("“" + with-stop(title, rest) + "”")
  }
  if rest == "." { rest = with-stop(start, ".").slice(start.len()) }
  if is-italic { emph(with-emphasis(start)) + rest } else { with-emphasis(start + rest.replace("..", ".")) }
}

/// Prints words from the bibliography file, maybe with the full stop after them.
#let words-in-entry(found, nested: false) = {
  let (_, words, ..rest) = found.text.split(regex(any-mark))
  let stop = rest.last()
  with-emphasis(with-stop(curly(words, nested: nested), stop))
}

/// Prints the words before or after a formula, which splits them because it isn't
/// text. They are in italics if the mark says so.
#let words-beside-formula(found) = {
  let text = unmarked(found.text)
  let is-end = found.text.contains(regex(word-ends))
  let words = if is-end and text.ends-with("”.") {
    with-stop(curly(text.slice(0, -4)), ".") + "”"
  } else if is-end and text.ends-with(".") {
    with-stop(curly(text.slice(0, -1)), ".")
  } else {
    curly(text)
  }
  if found.text.contains(regex("[" + marks.italic + "]")) { emph(words) } else { words }
}

/// Prints the day, or nothing if only the year is known. Then the full stop or
/// comma after it stays only if there is something else before it.
#let day-in-entry(found) = {
  let (before, day, after) = found.text.split(regex(any-mark))
  if day.trim() != "" { return before + day.trim() + after }
  if before in ("", " ") { after.replace(regex("[.,]"), "") } else { after.trim(")") }
}

/// Prints pages with a dash: "12–14" for `@key[12-14]`.
#let pages-in-citation(found) = { show page-range: with-dash; unmarked(found.text) }

/// Prints a surname without its suffix, such as "Jr.", and with a capital: "De
/// Koning". A surname in `shared` gets the initials: "A. de Koning".
#let name-in-citation(shared, suffixes, found) = {
  let parts = found.text.split(regex(any-mark))
  let given = if parts.len() > 3 { parts.at(1) } else { "" }
  let prefix = given.split(".").last().trim()
  let initials = given.slice(0, given.len() - prefix.len()).trim()
  let family = parts.at(-2)
  let suffix = suffixes.find(suffix => family.ends-with(" " + suffix))
  if suffix != none { family = family.slice(0, -suffix.len() - 1) }
  let surname = (prefix, family).filter(part => part != "").join(" ").replace("'", "’")
  if lower(surname) in shared and initials != "" {
    initials + " " + curly(surname)
  } else if prefix != "" {
    curly(upper(surname.first()) + surname.slice(surname.first().len()))
  } else {
    curly(surname)
  }
}

/// `body` with the marked parts of its citations and entries printed.
#let print-marked-parts(works, body) = {
  let letters = year-letters(works)
  let suffixes = works.values().map(work => work.people.map(one => one.suffix)).flatten().filter(suffix => suffix != "")
  let names = regex(marked("key") + "[^" + marks.label.first() + "]*(?:" + marked("label") + "|" + marks.label.first() + ")\.?")
  // Of these rules a later one goes first, so this one gets what is left
  show regex(marked("key") + "|" + any-mark): none
  show regex(word-starts + no-mark): words-beside-formula
  show regex(no-mark + word-ends + "(”?" + marks.label.first() + "+)?\.?"): words-beside-formula
  // An empty day between a journal and the full stop counts as nothing
  let empty-day = marks.day.clusters().join("\s*")
  show regex(marked("italic") + "(, " + empty-day + ")?\.?"): found => emph(words-in-entry(found))
  show regex(marked("quoted") + "\.?"): words-in-entry.with(nested: true)
  show regex(marked("words") + "\.?"): words-in-entry
  show regex("(, | \(| )?" + marked("day") + "\)?(\.|, )?"): day-in-entry
  // A full citation in the text has the names of an entry too
  show names: names-in-entry.with(())
  show bibliography: it => { show names: names-in-entry.with(repeated(works)); it }
  show regex(marked("year")): found => letters.at(unmarked(found.text), default: "")
  // This form of a citation has no key
  show cite.where(form: "year"): it => it + letters.at(str(it.key), default: "")
  show regex(marked("pages")): pages-in-citation
  show regex("(" + marked("given") + "\s)?" + marked("family")): name-in-citation.with(shared-surnames(works), suffixes)
  // Files in the .bib format have "and others" for "et al."
  show regex("(and|en) [" + marks.family + marks.words + "]others[" + marks.family + marks.words + "]\.?"): "et al."
  body
}
