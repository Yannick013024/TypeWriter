// TypeWriter Chicago: essays and theses in the Chicago author-date style.

#let variants = ("short-essay", "thesis")

/// The template. Use it with `#show: chicago.with(…)`.
#let chicago(variant: "short-essay", ..arguments, body) = {
  assert(
    variant in variants,
    message: "unknown variant " + repr(variant) + ": use " + variants.map(repr).join(" or "),
  )
  body
}
