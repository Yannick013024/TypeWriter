// Reads the entries of a .bib file by the same rules as Typst.

/// The start of `text`, to show where an error is.
#let start-of(text) = text.match(regex("^\s*(.{0,40})")).captures.first()

/// The text of every entry in a .bib file, such as "book{key, title = {…}".
#let split-entries(file) = {
  let entries = ()
  let start = none
  let depth = 0
  // The mark that ends a comment or a value in quotation marks
  let closing = none
  for mark in file.matches(regex("\\\\.|[@{}\"%\n]")) {
    if closing != none {
      if mark.text == closing { closing = none }
    } else if mark.text == "%" and depth < 2 {
      closing = "\n"
    } else if start == none {
      if mark.text == "@" { start = mark.end }
    } else if mark.text == "{" {
      depth += 1
      if depth == 1 and lower(file.slice(start, mark.start)).trim() == "comment" { (start, depth, closing) = (none, 0, "}") }
    } else if mark.text == "}" {
      depth -= 1
      if depth == 0 {
        entries.push(file.slice(start, mark.start))
        start = none
      }
    } else if mark.text == "\"" and depth == 1 {
      closing = "\""
    }
  }
  // An entry without an end: reading its fields gives the error
  if start != none { entries.push(file.slice(start)) }
  entries
}

/// The length of the value at the start of `text`, in braces or in quotation
/// marks, or none if it has no end.
#let closed-length(text) = {
  let depth = 0
  for mark in text.matches(regex("\\\\.|[{}\"]")) {
    if text.first() == "\"" {
      if mark.text == "\"" and mark.start > 0 { return mark.end }
    } else if mark.text == "{" {
      depth += 1
    } else if mark.text == "}" {
      depth -= 1
      if depth == 0 { return mark.end }
    }
  }
}

/// The fields in `text`, such as "title = {…}, year = 2001". A word without
/// marks around it is a number or a name in `strings`.
#let read-fields(text, strings, entry) = {
  let fields = (:)
  let rest = text
  // Gives what `pattern` finds at the start of the rest
  let find(rest, pattern) = {
    let found = rest.match(regex("^(?:" + pattern + ")"))
    if found == none {
      assert(false, message: "can't read the entry " + entry + " in the bibliography file, from here: " + start-of(rest))
    }
    found
  }
  let gap = "(?:\s|%[^\n]*)*"
  rest = rest.slice(find(rest, gap).end)
  while rest != "" {
    let name = find(rest, "([^\s{}\"#,=%]+)\s*=\s*(?:[^\s,}])")
    rest = rest.slice(name.end - 1)
    let value = ""
    let joined = true
    while joined {
      let bare = rest.match(regex("^[^\s{}\"#,=%]+"))
      let length = if bare == none { closed-length(rest) } else { bare.end }
      if length == none { find(rest, "$") }
      let piece = rest.slice(0, length)
      value += if bare == none { piece.slice(1, -1) } else if piece.contains(regex("^\d")) { piece } else { strings.at(piece, default: "") }
      rest = rest.slice(length)
      let joint = rest.match(regex("^\s*#\s*"))
      joined = joint != none
      if joined { rest = rest.slice(joint.end) }
    }
    fields.insert(lower(name.captures.first()), value)
    rest = rest.slice(find(rest, gap + "(?:$|," + gap + ")").end)
  }
  fields
}

/// The entries of a .bib file by key, with `kind`, such as "book", and `text`,
/// from which `read-fields` gets the fields, and the `strings` of the file.
#let read-entries(file) = {
  let entries = (:)
  let strings = (:)
  for entry in split-entries(file) {
    let head = entry.match(regex("^(\w+)\s*\{\s*(?:([^\s,}]+)\s*,)?"))
    assert(head != none, message: "can't read this entry in the bibliography file: @" + start-of(entry))
    let (kind, key) = head.captures
    let kind = lower(kind)
    if kind == "string" {
      strings += read-fields(entry.slice(entry.position("{") + 1), strings, "@" + kind)
    } else if kind != "preamble" and key != none {
      entries.insert(key, (kind: kind, text: entry.slice(head.end)))
    }
  }
  (entries: entries, strings: strings)
}

/// What an entry can take from another one, by its kind, as far as the template
/// needs it. This is the list of Typst, which gives other kinds the last line.
/// Copied from Typst 0.15.1: `tests/entries.rs` must pass on every Typst update.
#let taken-fields = (
  ("article suppperiodical", "author editor translator journaltitle issuetitle date"),
  ("book mvbook", "author editor translator publisher date"),
  ("booklet", "author editor"),
  ("inbook bookinbook suppbook incollection suppcollection inreference", "author editor translator publisher booktitle date"),
  ("inproceedings conference", "author editor organization publisher booktitle date"),
  ("manual", "author editor organization publisher"),
  ("misc software", "author editor organization"),
  ("online electronic www", "author editor organization date"),
  ("dataset", "author editor organization publisher date"),
  ("mastersthesis phdthesis", "author school date"),
  ("thesis report techreport", "author institution date"),
  ("patent", "author date"),
  ("unpublished", "author"),
  ("proceedings mvproceedings", "editor organization publisher date"),
  ("periodical", "editor issuetitle date"),
  ("", "editor translator publisher date"),
).map(((kinds, fields)) => (kinds: kinds.split(" "), fields: fields.split(" ")))

/// The fields of the entry `key` in what `read-entries` gives, with its `kind`.
/// What it lacks comes from the entries that it names as `crossref` or `xdata`.
#let entry-fields(file, key) = {
  let (kind, text) = file.entries.at(key)
  let fields = read-fields(text, file.strings, key)
  let others = fields.at("crossref", default: "") + "," + fields.at("xdata", default: "")
  for other in others.split(",").map(key => key.trim()).filter(key => key in file.entries) {
    let given = entry-fields(file, other)
    if "title" in given and given.kind in ("book", "collection", "periodical", "proceedings", "reference") {
      given.booktitle = given.title
      if given.kind == "periodical" { given.journaltitle = given.title }
    }
    for (name, other-name) in (("journaltitle", "journal"), ("institution", "school"), ("school", "institution")) {
      if name not in given and other-name in given { given.insert(name, given.at(other-name)) }
    }
    let taken = taken-fields.find(line => kind in line.kinds or line.kinds == ("",)).fields
    // Typst prefers the date of the other
    if "date" in taken and ("date" in given or "year" in given) {
      taken.push("year")
      for name in ("date", "year") { let _ = fields.remove(name, default: none) }
    }
    given = given.pairs().filter(((name, _)) => name in taken).to-dict()
    fields = given + fields
  }
  fields + (kind: kind)
}
