// TypeWriter Chicago: essays and theses in the Chicago author-date style.

#let variants = ("short-essay", "thesis")

#let title-page(title, subtitle, author) = page(align(center + horizon, {
  text(20pt, strong(title))
  if subtitle != none { parbreak() + text(16pt, subtitle) }
  parbreak() + author
}))

/// The template. Use it with `#show: chicago.with(…)`.
#let chicago(variant: "short-essay", title: none, subtitle: none, author: none, ..arguments, body) = {
  assert(
    variant in variants,
    message: "unknown variant " + repr(variant) + ": use " + variants.map(repr).join(" or "),
  )
  let empty = (none, "", [])
  assert(title not in empty, message: "the title is missing: add title: [Your title]")
  assert(author not in empty, message: "the author is missing: add author: [Your name]")
  title-page(title, subtitle, author)
  body
}
