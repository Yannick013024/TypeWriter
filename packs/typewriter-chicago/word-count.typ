// Counts the words of a text.

#let sequence = [a #none b].func()
#let styled = text(red)[a].func()

/// Elements whose words don't count: tables, illustrations with their titles and
/// source lines, citations, the bibliography and formulas. Only the text in the
/// frame of a box counts.
#let left-out = (table, grid, figure, cite, ref, bibliography, outline, math.equation, metadata)

/// Elements that can be part of a word, as in "#strong[woor]den".
#let inline = (sequence, styled, strong, emph, underline, overline, strike, highlight, smallcaps, link, super, sub, box)

/// The frame with the text of a box, without the title and the source line.
#let frame-of(box) = {
  let body = box.body
  if body.func() == sequence { body.children.find(part => part.func() == rect) } else { body }
}

/// The text of `it`, with spaces around everything that ends a word.
#let plain(it) = {
  if type(it) == content and it.func() == figure and it.at("kind", default: none) == "box" {
    return " " + plain(frame-of(it)) + " "
  }
  if type(it) != content or it.func() in left-out { return "" }
  if it.func() == smartquote { return "'" }
  if it.has("text") { return it.text }
  // A box with a width is a column
  let is-inline = it.func() in inline and it.at("width", default: auto) == auto
  // The supplement of a heading is only printed in references to it, and the
  // attribution is the source of a quotation
  let fields = it.fields().pairs().filter(((name, _)) => name not in ("supplement", "attribution"))
  let parts = fields.map(((_, part)) => part).flatten().map(plain)
  if is-inline { parts.join(default: "") } else { " " + parts.join(" ", default: "") + " " }
}

/// The number of words in `body`: pieces between spaces with a letter or digit.
#let count-words(body) = plain(body).split().filter(word => word.contains(regex("[\p{L}\p{N}]"))).len()
