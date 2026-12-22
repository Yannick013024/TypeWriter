// Replaces repeated citations by "ibid." in the text itself, before Typst lays
// it out. Looking up the previous citation during the layout takes more passes
// than Typst allows.

#import "sources.typ": elements, parts

#let sequence = [a #none b].func()
#let space = [ ].func()
#let styled = text(red)[a].func()

/// Elements that get their contents only during the layout.
#let unreadable = ((context none).func(), layout(_ => none).func())

/// The key of a citation, or none for anything else.
#let citation-key(it, works) = {
  let key = if it.func() == ref { str(it.target) } else if it.func() == cite { str(it.key) }
  if key != none and key in works { key }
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
      list.push((key: key, alone: not adjacent, form: form, after-hidden: hidden))
      hidden = false
    }
    adjacent = key != none
  }
  list
}

/// For every citation in `body`: whether it repeats the one before it, with both
/// standing alone. A citation with the name in the sentence stays complete.
#let find-repeats(body, works) = {
  let list = citations(body, works)
  list.zip((none,) + list).map(((here, before)) => {
    let repeats = before != none and before.form != none and here.key == before.key
    repeats and here.alone and before.alone and here.form == "normal" and not here.after-hidden
  })
}

/// A hyphen between numbers, which becomes a dash: "12–14".
#let page-range = regex("\d-\d")
#let with-dash(range) = range.text.replace("-", "–")

#let ibid(citation) = {
  let pages = citation.at("supplement", default: auto)
  if pages in (none, auto) [(ibid.)] else [(ibid., #{ show page-range: with-dash; pages })]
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
  if it.func() == sequence { return fields.children.join() }
  if it.func() == styled { return styled(fields.child, fields.styles) }
  let body = fields.remove("body")
  let name = fields.remove("label", default: none)
  let new = (it.func())(..fields, body)
  if name == none { new } else [#new#name]
}

/// `body` with "ibid." for repeated citations.
#let with-ibid(body, works) = replace(body, find-repeats(body, works), works)
