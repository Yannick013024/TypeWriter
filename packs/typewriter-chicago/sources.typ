// Reads the cited works from the text and from the bibliography file. The
// template needs this before Typst lays out the citations, because asking for
// it afterwards takes more passes than Typst allows.

#import "bib.typ": entry-fields, read-entries
#import "names.typ": person, person-from, split-surname
#import "tex.typ": fold, split-at-top, without-tex

#let sequence = [a #none b].func()
#let styled = text(red)[a].func()

/// The `parts` of a sequence as one. The empty part after a sequence with a label
/// keeps Typst from merging it with its neighbours, which would move the label.
#let join-parts(parts) = (
  parts.map(it => if it.func() == sequence and it.has("label") [#it#[]] else { it }).join()
)

/// The people that a citation can name; the first of these that a work has.
#let roles = ("author", "editor", "translator")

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
/// Copied from Typst 0.15.1: `tests/entries.rs` must pass on every Typst update.
#let year-in(date) = {
  let date = upper(date.trim()).replace(regex("[?~%]$"), "").replace(regex("^\d{2}(XX|\dX)$"), year => year.text.replace("X", "9"))
  let ends = date.split("/").map(end => end.trim())
  let closed = ends.filter(end => end not in ("", ".."))
  let years = closed.map(end => end.match(regex("^(\d{4})(-(0[1-9]|1[0-2]|XX)(-(0[1-9]|[12]\d|3[01]|XX))?)?(T.*)?$")))
  if ends.len() < 3 and years != () and none not in years { years.last().captures.first() }
}

/// A work with `people`, `others` for "and others" after them, `stand-in` for a
/// work without people, `year` and `title`, from the fields of an entry. The
/// title is the stand-in if the fields have no other.
#let work(fields) = {
  let fields = fields.pairs().filter(((_, value)) => value != () and (type(value) != str or value.trim() != "")).to-dict()
  let role = roles.find(role => role in fields)
  let title = without-tex(fields.at("title", default: ""))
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
    stand-in: without-tex(fields.at("stand-in", default: title)),
    by-title: "stand-in" not in fields,
    year: year,
    title: title,
  )
}

/// Kinds of entries in a .bib file that are never a website.
#let printed-kinds = "book mvbook bookinbook inbook suppbook collection mvcollection incollection suppcollection reference mvreference inreference proceedings mvproceedings inproceedings conference periodical suppperiodical thesis mastersthesis phdthesis manual unpublished patent dataset".split(" ")

/// The field of an entry in a .bib file that takes the place of missing people:
/// the newspaper of an article, or the organisation behind a website or report.
/// None if the work goes by its title.
#let stand-in-field(fields) = {
  let organisation = ("organization", "institution", "school")
  let names = if fields.kind == "article" {
    ("issuetitle", "journaltitle", "journal")
  } else if fields.kind in ("online", "electronic", "www") {
    ("series",) + organisation
  } else if fields.kind in ("report", "techreport") or ("url" in fields and fields.kind not in printed-kinds) {
    organisation
  } else {
    ()
  }
  names.find(name => fields.at(name, default: "").trim() != "")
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
    if fields.kind == "proceedings" and fields.at("issuetitle", default: "").trim() != "" { fields.title = fields.issuetitle }
    let stand-in = stand-in-field(fields)
    if stand-in != none { fields.stand-in = fields.at(stand-in) }
    works.insert(key, work(fields))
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
/// Copied from Typst 0.15.1: `tests/entries.rs` must pass on every Typst update.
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

/// The date of an entry or else of its parents. Typst doesn't look further.
#let date-of(entry) = (entry, ..as-array(entry.at("parent", default: ()))).map(one => one.at("date", default: none)).find(date => date != none)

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
    // The same stand-ins as for a .bib file
    let kinds = (kind, ..parents.map(kind-of))
    let is-website = kinds.any(kind => kind in ("web", "blog", "thread", "post")) or (kind == "misc" and "url" in entry)
    let is-article = kind == "article" and "proceedings" not in kinds
    let newspaper = if is-article or is-website { container.at("title", default: none) }
    let organisation = if is-website or "report" in kinds { entry.at("organization", default: none) }
    let fields = (
      title: entry.at("title", default: none),
      stand-in: if newspaper != none { newspaper } else { organisation },
      date: date-of(entry),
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

/// The text before a comma in a .bib file, such as "Moss, " or "Kim Moss and Hof, ".
#let before-comma = {
  let in-braces = "\\{(?:[^{},]|\\{[^{},]*\\})*\\}"
  regex("(?:\\\\.|[^\\\\,{}\"]|" + in-braces + ")+,")
}

/// "'t" at the start of a surname, also after a preposition.
#let prefix-with-t = regex("^(\s*)(\{?)((?:(?i:aan|bij|in|onder|op|over|uit|van|voor)[\s~]+)?['’‘]t)\s")

/// `text` from a .bib file with braces around prefixes such as "Van 't". Without
/// them Typst takes only "Van" as the prefix. This also happens after a comma in
/// other fields, such as a title, where Typst prints the same with the braces.
#let with-marked-prefixes(text) = {
  // Most files have no such name, and reading all names takes time
  if not text.contains(regex("['’‘]t\s")) { return text }
  text.replace(before-comma, found => {
    let surname = split-at-top(found.text, "\\s+and\\s+").last()
    let before = found.text.slice(0, found.text.len() - surname.len())
    before + surname.replace(prefix-with-t, found => {
      let (space, brace, prefix) = found.captures
      // Typst doesn't make the apostrophe curly itself in a separate prefix
      space + "{" + prefix.replace("'", "’") + "} " + brace
    })
  })
}

/// A person in a YAML file such as "Van 't Hof, Kim", with the prefix in a field of
/// its own.
#let with-prefix-field(person) = {
  if type(person) != str { return person }
  let parts = person.split(",").map(part => part.trim())
  let found = parts.first().match(prefix-with-t)
  if parts.len() == 1 or found == none { return person }
  let suffix = if parts.len() > 2 { (suffix: parts.at(1)) }
  let prefix = found.captures.last().replace("'", "’")
  (name: parts.first().slice(found.end).trim(), prefix: prefix, given-name: parts.last()) + suffix
}

/// `value` from a YAML file with such fields for all people in it.
#let with-prefix-fields(value) = {
  if type(value) == array { return value.map(with-prefix-fields) }
  if type(value) != dictionary { return value }
  for (name, part) in value {
    // A dictionary is a work with this key, or a person with fields
    value.at(name) = if name not in ("author", "editor", "names") or type(part) == dictionary {
      with-prefix-fields(part)
    } else if type(part) == array {
      part.map(with-prefix-field)
    } else {
      with-prefix-field(part)
    }
  }
  value
}

/// A bibliography file without what Typst misunderstands: empty names and dates,
/// prefixes such as "Van 't", and accented letters in braces, such as "{\\'A}" at
/// the start of a surname.
#let clean(source) = {
  if type(source) != bytes { return source }
  if not is-bib(source) {
    let entries = yaml(source)
    let cleaned = with-prefix-fields(without-empty(entries))
    return if cleaned == entries { source } else { bytes(yaml.encode(cleaned)) }
  }
  let empty = regex("(?i)([,\s])(?:[\w-]+\s*=\s*(?:\{\s*\}|\"\s*\")\s*,?\s*(?:%[^\n]*\s*)?)+")
  let letter = regex("\\{\\\\(?:[`'^~=.\"]\\s*\\{?\\p{L}\\}?|[urHvdck]\\s*\\{\\p{L}\\}|(?:o|O|l|L|ae|AE|oe|OE|aa|AA))\\}")
  let text = str(source).replace(empty, found => found.captures.first()).replace(letter, found => without-tex(found.text))
  bytes(with-marked-prefixes(text))
}

/// `body` with clean files in its bibliographies.
#let with-clean-sources(body) = {
  if elements(body).all(it => it.func() != bibliography or as-array(it.sources).map(clean) == as-array(it.sources)) { return body }
  if body.func() == sequence { return join-parts(body.children.map(with-clean-sources)) }
  if body.func() == styled { return styled(with-clean-sources(body.child), body.styles) }
  if body.func() != bibliography { return body }
  let fields = body.fields()
  let sources = as-array(fields.remove("sources")).map(clean)
  bibliography(..fields, sources)
}

/// Whether a citation of `work` names only the first author.
#let is-shortened(work) = work.people.len() + int(work.others) > 3

/// `name` for sorting: without the article at the start of a title or the name of
/// an organisation, as in the 17th edition.
#let without-article(name) = fold(lower(name).replace(regex("^[^\p{L}\p{N}]*?(the|an?|de|het|een|['’`][tn])\s+"), ""))

/// The place of a work in the bibliography: by surname without the prefix, with
/// one author before that author with others, then by year and title.
#let sort-key(work) = {
  let people = work.people.map(one => {
    let name = if one.surname == one.name and one.given == "" { without-article(one.name) } else { fold(one.name) }
    name + "\u{2}" + fold(one.given)
  })
  if work.others { people.push("et al") }
  let names = if people.len() > 0 { people.join("\u{1}") } else { without-article(work.stand-in) + "\u{2}" }
  let year = if work.year == none { "~" } else { work.year }
  (names, year, without-article(work.title)).join("\u{0}")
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
    assert(work.people != () or work.stand-in != "", message: entry + "has no author, editor or title")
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
    if not work.by-title { (false, ((work.stand-in, "", ""),)) }
  }
  let list = works.pairs().map(((key, work)) => (key, names(work)))
  list.zip(((none, none),) + list).filter(((here, before)) => here.last() != none and here.last() == before.last()).map(((here, _)) => here.first())
}
