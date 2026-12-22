// Reads the cited works from the text and from the bibliography file. The
// template needs this before Typst lays out the citations, because asking for
// it afterwards takes more passes than Typst allows.

/// The people that a citation can name; the first of these that a work has.
#let roles = ("author", "editor", "translator")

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

/// The value at the start of `text`: in braces, in quotation marks or bare.
#let bib-value(text) = {
  if not text.starts-with(regex("[{\"]")) { return text.split(regex("[,\n}]")).first().trim() }
  let depth = 0
  for mark in text.matches(regex("\\\\.|[{}\"]")) {
    if mark.text == "{" { depth += 1 }
    if mark.text == "}" { depth -= 1 }
    let closes = if text.first() == "{" { mark.text == "}" } else { mark.text == "\"" and mark.start > 0 }
    if closes and depth == 0 { return text.slice(1, mark.start) }
  }
  ""
}

/// The fields `names` of every entry in a .bib file, by key.
#let read-bib(text, names) = {
  let works = (:)
  for entry in text.split(regex("(?m)^\s*@")).slice(1) {
    let start = entry.match(regex("^\w+\s*\{\s*([^,\s]+)\s*,"))
    if start == none { continue }
    let work = (:)
    for name in names {
      let field = entry.match(regex("(?i)[,\s]" + name + "\s*=\s*"))
      if field != none { work.insert(name, bib-value(entry.slice(field.end))) }
    }
    works.insert(start.captures.first(), work)
  }
  works
}

/// The entries of a bibliography file in the YAML format of Typst, by key.
#let read-yaml(source) = {
  let works = yaml(source)
  for (key, work) in works.pairs() {
    for role in roles.filter(role => role in work) {
      let people = work.at(role)
      works.at(key).insert(role, if type(people) == array { people } else { (people,) })
    }
    let title = work.at("title", default: "")
    works.at(key).title = if type(title) == dictionary { title.value } else { str(title) }
  }
  works
}

/// The entries of a bibliography file, by key. In YAML no entry starts with "@".
#let read-source(source) = {
  let text = str(source)
  if text.contains(regex("(?m)^\s*@")) {
    let works = read-bib(text, roles + ("title",))
    for (key, work) in works.pairs() {
      for role in roles.filter(role => role in work) {
        works.at(key).insert(role, work.at(role).split(regex("\s+and\s+")))
      }
    }
    works
  } else {
    read-yaml(source)
  }
}

/// Splits "de Koning, Anne" or "Anne de Koning" into surname and initials. In
/// YAML a name can also be given in parts.
#let split-name(name) = {
  let name = if type(name) == dictionary {
    (name.at("prefix", default: "") + " " + name.name + "," + name.at("given-name", default: "")).trim()
  } else {
    name.trim()
  }
  let (surname, given) = if name.starts-with("{") and name.ends-with("}") and "," not in name {
    (name, "")
  } else if "," in name {
    let parts = name.split(",")
    (parts.first(), parts.last())
  } else {
    let words = name.split(regex("\s+"))
    let prefix = words.position(word => word.match(regex("^\p{Ll}")) != none)
    let start = if prefix == none { words.len() - 1 } else { prefix }
    (words.slice(start).join(" "), words.slice(0, start).join(" "))
  }
  let given = if given == none { "" } else { given }
  (
    surname: surname.replace(regex("[{}]"), "").trim(),
    initials: given.matches(regex("\p{Lu}")).map(initial => initial.text + ".").join(),
  )
}

/// The people that a citation of `work` names.
#let cited-people(work) = {
  let role = roles.find(role => role in work)
  if role == none { return () }
  let people = work.at(role).map(split-name)
  if people.len() > 3 { people.slice(0, 1) } else { people }
}

/// The works that `body` cites, by key, as far as its bibliography is given as
/// file contents.
#let cited-works(body) = {
  let works = (:)
  let cited = cited-keys(body)
  for list in elements(body).filter(it => it.func() == bibliography) {
    let sources = if type(list.sources) == array { list.sources } else { (list.sources,) }
    for source in sources {
      let name = if type(source) == str { source } else { "references.bib" }
      assert(
        type(source) == bytes,
        message: "the template must read the bibliography itself: use bibliography(read(\"" + name + "\", encoding: none))",
      )
      works += read-source(source)
    }
  }
  works.pairs().filter(((key, _)) => key in cited).to-dict()
}

/// The surnames that more than one cited person has.
#let shared-surnames(works) = {
  let people = works.values().map(cited-people).flatten()
  people
    .filter(one => people.any(other => (
      one.surname == other.surname
        and none not in (one.initials, other.initials)
        and not one.initials.starts-with(other.initials)
        and not other.initials.starts-with(one.initials)
    )))
    .map(person => person.surname)
    .dedup()
}
