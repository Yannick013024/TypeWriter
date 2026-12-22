// TypeWriter Chicago: essays and theses in the Chicago author-date style.

#let variants = ("short-essay", "thesis")

#let title-page(title) = page(align(center + horizon, text(20pt, strong(title))))

/// The template. Use it with `#show: chicago.with(…)`.
#let chicago(variant: "short-essay", title: none, author: none, ..arguments, body) = {
  assert(
    variant in variants,
    message: "unknown variant " + repr(variant) + ": use " + variants.map(repr).join(" or "),
  )
  let empty = (none, "", [])
  assert(title not in empty, message: "the title is missing: add title: [Your title]")
  assert(author not in empty, message: "the author is missing: add author: [Your name]")
  title-page(title)
  body
}
