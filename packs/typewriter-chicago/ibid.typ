// Replaces repeated citations by "ibid." in the text itself, before Typst lays
// it out. Looking up the previous citation during the layout takes more passes
// than Typst allows.

#import "sources.typ": elements, join-parts, parts, sequence, styled

#let space = [ ].func()

/// Elements that get their contents only during the layout.
#let unreadable = ((context none).func(), layout(_ => none).func())

/// The key of a citation, or none for anything else.
#let citation-key(it, works) = {
  let key = if it.func() == ref { str(it.target) } else if it.func() == cite { str(it.key) }
  if key != none and key in works { key }
}

/// The pages of a citation, or none.
#let pages-of(citation) = {
  let pages = citation.at("supplement", default: auto)
  if pages != auto { pages }
}

/// The citations in `body`, as dictionaries with `key`, `alone`: whether there is
/// no other citation next to it, and `form`: "normal" for "(Okely 1983)" and none
/// for an invisible citation, which stands for a source that is typed by hand.
/// `after-hidden` says that there can be other citations in between.
#let citations(body, works) = {
  let list = ()
  let adjacent = false
  let hidden = false
  for it in elements(body, whole: (ref, cite)) {
    if it.func() in (sequence, space) { continue }
    // There can be a citation inside that is not visible here
    if it.func() in unreadable { hidden = true }
    let key = citation-key(it, works)
    if key != none {
      if adjacent { list.last().alone = false }
      let form = it.at("form", default: "normal")
      list.push((key: key, alone: not adjacent, form: form, pages: pages-of(it), after-hidden: hidden))
      hidden = false
    }
    adjacent = key != none
  }
  list
}

/// For every citation in `body`: whether it repeats the one before it, with both
/// standing alone. A year without pages can be a word in the sentence, so it
/// stays. A name alone doesn't say which work it is about.
#let find-repeats(body, works) = {
  let last = none
  ()
  for here in citations(body, works) {
    if here.after-hidden { last = none }
    let can-repeat = here.form in ("normal", "prose") or (here.form == "year" and here.pages != none)
    (here.key == last and here.alone and can-repeat,)
    if here.form == "author" {
      if here.key != last { last = none }
    } else {
      last = if here.alone and here.form != none { here.key }
    }
  }
}

/// A hyphen between numbers, which becomes a dash: "12–14".
#let page-range = regex("\d-\d")
#let with-dash(range) = range.text.replace("-", "–")

/// `start` with the pages after it, if there are any.
#let with-pages(start, pages) = {
  start
  if start != none and pages != none [, ]
  if pages != none { show page-range: with-dash; pages }
}

/// What a repeated citation becomes: "(ibid., 82)", "Okely (ibid., 82)" or, for
/// a year, "ibid., 82".
#let ibid(citation) = {
  let form = citation.at("form", default: "normal")
  let words = with-pages([ibid.], pages-of(citation))
  if form == "year" { return words }
  if form == "prose" [#cite(citation.key, form: "author") ]
  [(#words)]
}

/// Elements that can be made again with other parts.
#let containers = (strong, emph, footnote, heading, quote, list.item, enum.item, block, box, pad)

/// `it` with "ibid." for its citations that are true in `repeats`, a list with
/// one value for each citation in `it`.
#let replace(it, repeats, works) = {
  if true not in repeats { return it }
  if type(it) == array {
    let new = ()
    for part in it {
      let count = citations(part, works).len()
      new.push(replace(part, repeats.slice(0, count), works))
      repeats = repeats.slice(count)
    }
    return new
  }
  if citation-key(it, works) != none { return ibid(it) }
  // Anything else keeps its full citations
  if it.func() not in (sequence, styled, ..containers) { return it }

  let fields = it.fields()
  for (name, part) in parts(it) {
    let count = citations(part, works).len()
    fields.insert(name, replace(part, repeats.slice(0, count), works))
    repeats = repeats.slice(count)
  }
  if it.func() == sequence { return join-parts(fields.children) }
  if it.func() == styled { return styled(fields.child, fields.styles) }
  let body = fields.remove("body")
  let name = fields.remove("label", default: none)
  // The number of a list item comes before its body, without a name
  let number = if "number" in fields { (fields.remove("number"),) }
  let new = (it.func())(..fields, ..number, body)
  if name == none { new } else [#new#name]
}

/// `body` with "ibid." for repeated citations.
#let with-ibid(body, works) = replace(body, find-repeats(body, works), works)
