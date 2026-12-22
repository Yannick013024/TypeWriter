// Reads the cited works from the text and from the bibliography file. The
// template needs this before Typst lays out the citations, because asking for
// it afterwards takes more passes than Typst allows.

#import "bib.typ": entry-fields, read-entries
#import "names.typ": person, person-from, split-surname
#import "tex.typ": fold, split-at-top, without-tex

#let sequence = [a #none b].func()
#let styled = text(red)[a].func()

/// The people that a citation can name; the first of these that a work has.
#let roles = ("author", "editor", "translator")

/// What a citation names if a work has none of these people.
#let stand-ins = ("container", "organization", "publisher", "title")

/// `value` as an array, because one value can stand without brackets.
#let as-array(value) = if type(value) == array { value } else { (value,) }

/// Whether `source` is a .bib file. A YAML file has no "@book{".
#let is-bib(source) = str(source).contains(regex("@\w+\s*[{\"]"))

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

/// The year that Typst prints for a date such as "2001-05", "2001~" or "200X".
/// From a period it takes the end. None if Typst doesn't understand the date.
#let year-in(date) = {
  let date = upper(date.trim()).replace(regex("[?~%]$"), "").replace(regex("^\d{2}(XX|\dX)$"), year => year.text.replace("X", "9"))
  let ends = date.split("/").map(end => end.trim())
  let closed = ends.filter(end => end not in ("", ".."))
  let years = closed.map(end => end.match(regex("^(\d{4})(-(0[1-9]|1[0-2]|XX)(-(0[1-9]|[12]\d|3[01]|XX))?)?(T.*)?$")))
  if ends.len() < 3 and years != () and none not in years { years.last().captures.first() }
}

/// A work with `people`, `others` for "and others" after them, `stand-in` for a
/// work without people, `year` and `title`, from the fields of an entry.
#let work(fields) = {
  let fields = fields.pairs().filter(((_, value)) => value != () and (type(value) != str or value.trim() != "")).to-dict()
  let role = roles.find(role => role in fields)
  let stand-in = stand-ins.find(name => name in fields)
  let year = if "date" in fields {
    year-in(fields.date)
  } else if "year" in fields {
    fields.year.match(regex("^\s*(\d{4})")).captures.first()
  }
  if year == none and "eventdate" in fields and fields.kind in ("inproceedings", "conference", "proceedings") { year = year-in(fields.eventdate) }
  let people = if role == none { () } else { fields.at(role) }
  let others = people.len() > 1 and people.last().surname == "others"
  (
    people: if others { people.slice(0, -1) } else { people },
    others: others,
    stand-in: if stand-in == none { "" } else { without-tex(fields.at(stand-in)) },
    year: year,
    title: without-tex(fields.at("title", default: "")),
  )
}

/// The fields of an entry in a .bib file with only the names in `stand-ins` that
/// belong to its kind, because Typst ignores the others.
#let with-stand-ins(fields) = {
  let (name, sources) = if fields.kind == "article" {
    ("container", ("issuetitle", "journaltitle", "journal"))
  } else if fields.kind in ("inbook", "incollection", "inproceedings", "conference") {
    ("container", ("booktitle",))
  } else if fields.kind in ("bookinbook", "suppbook", "suppperiodical", "suppcollection", "inreference") {
    ("container", ())
  } else if fields.kind in ("online", "electronic", "www") and "series" in fields {
    ("container", ("series",))
  } else {
    ("organization", ("organization", "institution", "school"))
  }
  let found = sources.find(source => source in fields)
  let value = if found != none { fields.at(found) }
  if "organization" in fields { let _ = fields.remove("organization") }
  if value != none { fields.insert(name, value) }
  if "publisher" in fields { fields.publisher = split-at-top(fields.publisher, "\\s+and\\s+").join(", ") }
  fields
}

/// The names of the fields with editors in an entry in a .bib file. Those with
/// another role, such as "director", don't count.
#let editor-fields(fields) = ("editor", "editora", "editorb", "editorc").filter(name => {
  lower(fields.at(name + "type", default: "editor").trim()) in ("editor", "continuator", "redactor", "reviser")
})

/// The works in a .bib file, by key. Only those in `keys` if it is given.
#let read-bib(text, keys) = {
  let file = read-entries(text)
  let works = (:)
  for key in file.entries.keys() {
    if keys != none and key not in keys { continue }
    let fields = entry-fields(file, key)
    let people(name) = if name in fields { split-at-top(fields.at(name), "\\s+and\\s+").map(person) } else { () }
    fields += (author: people("author"), editor: editor-fields(fields).map(people).flatten(), translator: people("translator"))
    works.insert(key, work(with-stand-ins(fields)))
  }
  works
}

/// The text of a value in YAML, which can be a dictionary with more details.
#let yaml-text(value) = {
  if type(value) == dictionary { value = value.at("value", default: value.at("name", default: "")) }
  str(value)
}

/// A person in YAML: "van der Berg, Jan" or a dictionary.
#let yaml-person(value) = {
  if type(value) == dictionary {
    return person-from(value.at("prefix", default: ""), value.name, value.at("given-name", default: ""), suffix: value.at("suffix", default: ""))
  }
  let parts = value.split(",").map(part => part.trim())
  let (prefix, surname) = split-surname(parts.first())
  person-from(prefix, surname, if parts.len() > 1 { parts.last() } else { "" }, suffix: if parts.len() > 2 { parts.at(1) } else { "" })
}

/// The kinds of works that can contain a work of a certain kind, in the order in
/// which Typst looks for them. Other kinds have no container.
#let containers = (
  article: ("book", "proceedings", "conference", "periodical", "newspaper", "blog", "reference", "web"),
  anthos: ("book", "anthology", "reference", "report"),
  chapter: ("book", "anthology", "reference", "report"),
  case: ("book", "anthology", "reference", "report"),
  report: ("book", "anthology"),
  web: ("web",),
  post: ("thread", "blog", "web"),
  thread: ("thread", "web", "blog"),
)

/// The kind of a parent in YAML that doesn't name its kind.
#let default-parents = (article: "periodical", chapter: "book", anthos: "anthology", web: "web", post: "post")

/// The value of `name` in an entry or else in its parents.
#let inherited(entry, name) = {
  if name in entry { return entry.at(name) }
  as-array(entry.at("parent", default: ())).map(parent => inherited(parent, name)).find(value => value != none)
}

/// The works in a bibliography file in the YAML format of Typst, by key. Only
/// those in `keys` if it is given.
#let read-yaml(source, keys) = {
  let works = (:)
  for (key, entry) in yaml(source) {
    if keys != none and key not in keys { continue }
    let kind = lower(entry.at("type", default: "misc"))
    let parents = as-array(entry.at("parent", default: ()))
    let kind-of(parent) = lower(parent.at("type", default: default-parents.at(kind, default: "misc")))
    let container = containers.at(kind, default: ()).map(kind => parents.find(parent => kind-of(parent) == kind)).find(it => it != none)
    if container == none { container = (:) }
    let translators = as-array(entry.at("affiliated", default: ())).filter(group => group.role == "translator")
    let people = (
      author: entry.at("author", default: ()),
      editor: entry.at("editor", default: container.at("editor", default: ())),
      translator: translators.map(group => as-array(group.names)).flatten(),
    )
    let fields = (
      title: entry.at("title", default: none),
      container: container.at("title", default: none),
      organization: entry.at("organization", default: none),
      publisher: inherited(entry, "publisher"),
      date: inherited(entry, "date"),
    )
    let fields = fields.pairs().filter(((_, value)) => value != none).map(((name, value)) => (name, yaml-text(value))).to-dict()
    for (role, names) in people.pairs().filter(((_, names)) => names != ()) {
      fields.insert(role, as-array(names).map(yaml-person))
    }
    works.insert(key, work(fields))
  }
  works
}

/// `value` from a YAML file without empty texts and arrays.
#let without-empty(value) = {
  let is-full((_, part)) = part not in ("", (), none)
  if type(value) == dictionary {
    value.pairs().map(((name, part)) => (name, without-empty(part))).filter(is-full).to-dict()
  } else if type(value) == array {
    value.map(without-empty).filter(part => is-full((none, part)))
  } else {
    value
  }
}

/// A bibliography file without what Typst misunderstands: empty names and dates,
/// and accented letters in braces, such as "{\\'A}" at the start of a surname.
#let clean(source) = {
  if type(source) != bytes { return source }
  if not is-bib(source) {
    let entries = yaml(source)
    let full = without-empty(entries)
    return if full == entries { source } else { bytes(yaml.encode(full)) }
  }
  let empty = regex("(?i)([,\s])(?:(?:author|editor|translator|date)\s*=\s*(?:\{\s*\}|\"\s*\")\s*,?\s*(?:%[^\n]*\s*)?)+")
  let letter = regex("\\{\\\\(?:[`'^~=.\"]\\s*\\{?\\p{L}\\}?|[urHvdck]\\s*\\{\\p{L}\\}|(?:o|O|l|L|ae|AE|oe|OE|aa|AA))\\}")
  bytes(str(source).replace(empty, found => found.captures.first()).replace(letter, found => without-tex(found.text)))
}

/// `body` with clean files in its bibliographies.
#let with-clean-sources(body) = {
  if elements(body).all(it => it.func() != bibliography or as-array(it.sources).map(clean) == as-array(it.sources)) { return body }
  if body.func() == sequence { return body.children.map(with-clean-sources).join() }
  if body.func() == styled { return styled(with-clean-sources(body.child), body.styles) }
  if body.func() != bibliography { return body }
  let fields = body.fields()
  let sources = as-array(fields.remove("sources")).map(clean)
  bibliography(..fields, sources)
}

/// Whether a citation of `work` names only the first author.
#let is-shortened(work) = work.people.len() + int(work.others) > 3

/// The place of a work in the bibliography: by surname without the prefix, with
/// one author before that author with others, then by year and title.
#let sort-key(work) = {
  let people = work.people.map(one => fold(one.name) + "\u{2}" + fold(one.given))
  if work.others { people.push("et al") }
  let names = if people.len() > 0 { people.join("\u{1}") } else { fold(work.stand-in) + "\u{2}" }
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
    for source in as-array(list.sources) {
      let name = if type(source) == str { source } else { "references.bib" }
      assert(
        type(source) == bytes,
        message: "the template must read the bibliography itself: use bibliography(read(\"" + name + "\", encoding: none))",
      )
      works += if is-bib(source) { read-bib(str(source), keys) } else { read-yaml(source, keys) }
    }
  }
  for (key, work) in works {
    let entry = "the entry " + key + " in the bibliography file "
    assert(work.people != () or work.stand-in != "", message: entry + "has no author, editor, publisher or title")
    assert(work.people.all(one => one.surname != ""), message: entry + "has an empty name")
  }
  let cited = cited-keys(body)
  works
    .pairs()
    .sorted(key: ((_, work)) => sort-key(work))
    .map(((key, work)) => (key, work + (cited: key in cited)))
    .to-dict()
}

/// The people that a citation of `work` names.
#let cited-people(work) = if is-shortened(work) { work.people.slice(0, 1) } else { work.people }

/// The surnames that more than one cited person has, in small letters, because a
/// prefix gets a capital in a citation.
#let shared-surnames(works) = {
  let people = works.values().filter(work => work.cited).map(cited-people).flatten()
  people
    .filter(one => people.any(other => (
      lower(one.surname) == lower(other.surname)
        and "" not in (one.initials, other.initials)
        and not one.initials.starts-with(other.initials)
        and not other.initials.starts-with(one.initials)
    )))
    .map(person => lower(person.surname))
    .dedup()
}

/// The letters after the year, by key. `works` with the same names and year in a
/// citation get a, b, c in the order of the bibliography. Typst can do this too,
/// but only for the first three of such groups.
#let year-letters(works) = {
  let shared = shared-surnames(works)
  let groups = (:)
  for (key, work) in works.pairs().filter(((_, work)) => work.year != none) {
    let names = cited-people(work).map(one => {
      let surname = lower(one.surname)
      if surname in shared { one.initials + " " + surname } else { surname }
    })
    if names == () { names = (lower(work.stand-in),) }
    let citation = repr((names, work.others or is-shortened(work), work.year))
    groups.insert(citation, groups.at(citation, default: ()) + (key,))
  }
  let letters = (:)
  for keys in groups.values().filter(keys => keys.len() > 1) {
    for (index, key) in keys.enumerate() { letters.insert(key, numbering("a", index + 1)) }
  }
  letters
}

/// The keys of works with the same names as the work before in the bibliography.
#let repeated(works) = {
  let names(work) = {
    if work.people != () { return (work.others, work.people.map(one => (one.surname, one.given, one.suffix))) }
    // A title is printed again, because it isn't a name
    if work.stand-in != work.title { (false, ((work.stand-in, "", ""),)) }
  }
  let list = works.pairs().map(((key, work)) => (key, names(work)))
  list.zip(((none, none),) + list).filter(((here, before)) => here.last() != none and here.last() == before.last()).map(((here, _)) => here.first())
}
