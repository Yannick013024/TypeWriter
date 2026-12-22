// Reads the cited works from the text and from the bibliography file. The
// template needs this before Typst lays out the citations, because asking for
// it afterwards takes more passes than Typst allows.

#import "tex.typ": fold, split-at-top, value-at-start, without-tex

/// The people that a citation can name; the first of these that a work has.
#let roles = ("author", "editor", "translator")

/// What a citation names if a work has none of these people. The names of the
/// fields differ between the two formats.
#let stand-ins = (
  ("journaltitle", "journal", "booktitle", "container"),
  ("organization", "institution", "school"),
  ("publisher",),
  ("title",),
).flatten()

/// The parts of `it` that can have citations, as pairs of a name and content, in
/// the order in which they are printed: the source of a quotation comes last.
#let parts(it) = {
  let fields = it.fields()
  if it.func() == quote and type(fields.at("attribution", default: none)) == label {
    fields.attribution = cite(fields.attribution)
  }
  let fields = fields.pairs().filter(((_, part)) => type(part) in (array, content))
  fields.filter(((name, _)) => name != "attribution") + fields.filter(((name, _)) => name == "attribution")
}

/// All elements inside `content`, in the order of the document. Those of the
/// kinds in `whole` are not opened.
#let elements(content, whole: ()) = {
  if type(content) == array { return content.map(elements.with(whole: whole)).flatten() }
  if type(content) != std.content { return () }
  if content.func() in whole { return (content,) }
  (content,) + parts(content).map(((_, part)) => elements(part, whole: whole)).flatten()
}

/// The keys that may be cited in `body`. A reference to a figure is also here.
#let cited-keys(body) = (
  elements(body)
    .map(it => if it.func() == ref { it.target } else if it.func() == cite { it.key })
    .filter(key => key != none)
    .map(str)
    .dedup()
)

/// The fields of one entry in a .bib file, without its type and key.
#let bib-fields(entry) = {
  let fields = (:)
  let name = entry.match(regex("^[\s,]*([\w-]+)\s*=\s*"))
  while name != none {
    let (value, length) = value-at-start(entry.slice(name.end))
    fields.insert(lower(name.captures.first()), value)
    entry = entry.slice(name.end + length)
    name = entry.match(regex("^[\s,]*([\w-]+)\s*=\s*"))
  }
  fields
}

/// A person from "de Koning, Anne" or "Anne de Koning". `surname` has the prefix,
/// `name` hasn't.
#let person(name) = {
  let name = name.trim()
  let (surname, given) = if value-at-start(name).last() == name.len() and name.starts-with("{") {
    return (surname: without-tex(name), name: without-tex(name), given: "", initials: "")
  } else if "," in name {
    let parts = name.split(",")
    (parts.first(), parts.last())
  } else {
    let words = name.split(regex("\s+"))
    let prefix = words.position(word => word.match(regex("^\p{Ll}")) != none)
    let start = if prefix == none { words.len() - 1 } else { prefix }
    (words.slice(start).join(" "), words.slice(0, start).join(" ", default: ""))
  }
  let surname = without-tex(surname)
  let given = without-tex(given)
  (
    surname: surname,
    name: surname.replace(regex("^(\p{Ll}[\p{L}'’]*\s+)+"), ""),
    given: given,
    initials: given.matches(regex("\p{Lu}")).map(initial => initial.text + ".").join(default: ""),
  )
}

/// A work with `people`, `stand-in` for a work without people, `year` and
/// `title`, from the fields of an entry.
#let work(fields) = {
  let role = roles.find(role => role in fields)
  let stand-in = stand-ins.find(name => name in fields)
  let date = fields.at("date", default: fields.at("year", default: ""))
  let year = date.match(regex("\d{4}"))
  (
    people: if role == none { () } else { fields.at(role).map(person) },
    stand-in: if stand-in == none { "" } else { without-tex(fields.at(stand-in)) },
    year: if year != none { year.text },
    title: without-tex(fields.at("title", default: "")),
  )
}

/// The works in a .bib file, by key. Only those in `keys` if it is given.
#let read-bib(text, keys) = {
  let entries = (:)
  for entry in text.split(regex("(?m)^\s*@")).slice(1) {
    let start = entry.match(regex("^\w+\s*\{\s*([^,\s]+)\s*,"))
    if start != none { entries.insert(start.captures.first(), entry.slice(start.end)) }
  }
  let works = (:)
  for (key, entry) in entries {
    if keys != none and key not in keys { continue }
    let fields = bib-fields(entry)
    // What an entry lacks comes from the one that it refers to
    let parent = entries.at(fields.at("crossref", default: ""), default: none)
    if parent != none { fields = bib-fields(parent) + fields }
    for role in roles.filter(role => role in fields) {
      fields.insert(role, split-at-top(fields.at(role), "and"))
    }
    works.insert(key, work(fields))
  }
  works
}

/// The text of a value in YAML, which can be a dictionary with more details.
#let yaml-text(value) = {
  if type(value) == dictionary { value = value.at("value", default: value.at("name", default: "")) }
  str(value)
}

/// The works in a bibliography file in the YAML format of Typst, by key. Only
/// those in `keys` if it is given.
#let read-yaml(source, keys) = {
  let works = (:)
  for (key, entry) in yaml(source) {
    if keys != none and key not in keys { continue }
    let as-array(value) = if type(value) == array { value } else { (value,) }
    let fields = (:)
    for name in ("title", "date", "organization", "publisher").filter(name => name in entry) {
      fields.insert(name, yaml-text(entry.at(name)))
    }
    for role in roles.filter(role => role in entry) {
      fields.insert(role, as-array(entry.at(role)))
    }
    for group in as-array(entry.at("affiliated", default: ())) {
      if group.role == "translator" { fields.translator = as-array(group.names) }
    }
    if "parent" in entry {
      let parent = as-array(entry.parent).first()
      if "title" in parent { fields.container = yaml-text(parent.title) }
      if "date" not in fields and "date" in parent { fields.date = yaml-text(parent.date) }
    }
    for role in roles.filter(role => role in fields) {
      fields.insert(role, fields.at(role).map(name => {
        if type(name) != dictionary { return name }
        name.at("prefix", default: "") + " " + name.name + "," + name.at("given-name", default: "")
      }))
    }
    works.insert(key, work(fields))
  }
  works
}

/// The place of a work in the bibliography: by surname without the prefix, with
/// one author before that author with others, then by year and title.
#let sort-key(work) = {
  let people = work.people.map(one => fold(one.name) + "\u{2}" + fold(one.given))
  let names = if people.len() > 0 { people.join("\u{1}") } else { fold(work.stand-in) }
  let year = if work.year == none { "~" } else { work.year }
  (names, year, fold(work.title)).join("\u{0}")
}

/// The works in the bibliography of `body`, by key, in the order of the
/// bibliography. `cited` says whether the text cites them: a bibliography with
/// `full: true` has others too.
#let listed-works(body) = {
  let works = (:)
  for list in elements(body).filter(it => it.func() == bibliography) {
    let keys = if not list.at("full", default: false) { cited-keys(body) }
    let sources = if type(list.sources) == array { list.sources } else { (list.sources,) }
    for source in sources {
      let name = if type(source) == str { source } else { "references.bib" }
      assert(
        type(source) == bytes,
        message: "the template must read the bibliography itself: use bibliography(read(\"" + name + "\", encoding: none))",
      )
      // In YAML no entry starts with "@"
      works += if str(source).contains(regex("(?m)^\s*@")) { read-bib(str(source), keys) } else { read-yaml(source, keys) }
    }
  }
  let cited = cited-keys(body)
  works
    .pairs()
    .sorted(key: ((_, work)) => sort-key(work))
    .map(((key, work)) => (key, work + (cited: key in cited)))
    .to-dict()
}

/// The people that a citation of `work` names.
#let cited-people(work) = if work.people.len() > 3 { work.people.slice(0, 1) } else { work.people }

/// The surnames that more than one cited person has.
#let shared-surnames(works) = {
  let people = works.values().filter(work => work.cited).map(cited-people).flatten()
  people
    .filter(one => people.any(other => (
      one.surname == other.surname
        and "" not in (one.initials, other.initials)
        and not one.initials.starts-with(other.initials)
        and not other.initials.starts-with(one.initials)
    )))
    .map(person => person.surname)
    .dedup()
}

/// The letters after the year, by key. `works` with the same names and year in a
/// citation get a, b, c in the order of the bibliography. Typst can do this too,
/// but only for the first three of such groups.
#let year-letters(works) = {
  let shared = shared-surnames(works)
  let groups = (:)
  for (key, work) in works.pairs().filter(((_, work)) => work.year != none) {
    let names = cited-people(work).map(one => if one.surname in shared { one.initials + one.surname } else { one.surname })
    let citation = repr((names, work.people.len() > 3, if names == () { work.stand-in }, work.year))
    groups.insert(citation, groups.at(citation, default: ()) + (key,))
  }
  let letters = (:)
  for keys in groups.values().filter(keys => keys.len() > 1) {
    for (index, key) in keys.enumerate() { letters.insert(key, numbering("a", index + 1)) }
  }
  letters
}

/// The keys of works with the same people as the work before in the bibliography.
#let repeated(works) = {
  let names = works.pairs().map(((key, work)) => (
    key: key,
    names: if work.people == () { work.stand-in } else { work.people.map(one => (one.surname, one.given)) },
  ))
  names.zip((none,) + names).filter(((here, before)) => before != none and here.names == before.names).map(((here, _)) => here.key)
}
