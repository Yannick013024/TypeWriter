// Indents a paragraph after a block quotation, an illustration, a list or a
// formula. Typst only indents a paragraph directly after another. The setting
// that indents all of them would also reach the first one of a section.

#import "sources.typ": join-parts, sequence, styled

#let space = [ ].func()

/// Elements after which a new paragraph is indented.
#let blocks = (figure, table, grid, image, rect, block, align, list.item, enum.item, terms.item)

/// Elements that can start a paragraph.
#let inline = (text, smartquote, strong, emph, underline, overline, strike, highlight, smallcaps, sub, super, link, ref, cite, footnote, box)

/// Elements that can be a block or a part of a paragraph.
#let both = (quote, math.equation, raw)

#let is-block(it) = it.func() in blocks or (it.func() in both and it.at("block", default: false))
#let is-inline(it) = it.func() in inline or (it.func() in both and not it.at("block", default: false))

/// Whether nothing of `it` is visible, so that it doesn't start a paragraph.
#let is-invisible(it) = it.func() in (space, v, metadata) or (it.func() == cite and it.at("form", default: "normal") == none)

/// `it` with its indents, and the place where it ends: "block" directly after a
/// block, "new" if a blank line follows that, and none anywhere else.
#let indent-from(it, place) = {
  if it.func() == sequence {
    if it.children == () { return (it, place) }
    let new = ()
    for part in it.children {
      (part, place) = indent-from(part, place)
      new.push(part)
    }
    let label = it.at("label", default: none)
    return (if label == none { join-parts(new) } else [#join-parts(new)#label], place)
  }
  if it.func() == styled {
    let (child, place) = indent-from(it.child, place)
    return (styled(child, it.styles), place)
  }
  if is-invisible(it) { return (it, place) }
  if it.func() == parbreak { return (it, if place != none { "new" }) }
  if is-block(it) { return (it, "block") }
  if place == "new" and is-inline(it) { it = context h(par.first-line-indent.amount) + it }
  (it, none)
}

/// `body` with an indent for each new paragraph after a block.
#let with-indents(body) = indent-from(body, none).first()
