// TypeWriter Chicago: essays and theses in the Chicago author-date style.

#let margin = 2.54cm
#let variants = ("short-essay", "thesis")

/// The word for the language of the text around it.
#let translate(nl: "", en: "") = context if text.lang == "nl" { nl } else { en }

#let title-page(title, subtitle, author, student-number) = page(numbering: none, align(center + horizon, {
  text(20pt, strong(title))
  if subtitle != none { parbreak() + text(16pt, subtitle) }
  parbreak() + author
  if student-number != none [#parbreak() #translate(nl: "Studentnummer", en: "Student number"): #student-number]
}))

/// What a thesis has on top of an essay.
#let thesis(body) = {
  // Chapters and sections have numbers, subsections don't
  set heading(numbering: (..numbers) => if numbers.pos().len() < 3 { numbering("1.1", ..numbers) })
  show heading.where(level: 1): it => pagebreak(weak: true) + it
  outline()
  pagebreak(weak: true)
  body
}

/// Leaves out the indent of a paragraph at the top of a page.
#let flush-at-page-top(paragraph) = {
  let y = paragraph.location().position().y
  // In the first pass of the layout every position is still 0
  let at-top = y > 0pt and y < margin + 1pt
  if at-top and paragraph.first-line-indent.amount > 0pt {
    par(first-line-indent: 0pt, paragraph.body)
  } else {
    paragraph
  }
}

/// The template. Use it with `#show: chicago.with(…)`.
#let chicago(lang: "nl", variant: "short-essay", title: none, subtitle: none, author: none, student-number: none, justify: false, ..arguments, body) = {
  assert(
    variant in variants,
    message: "unknown variant " + repr(variant) + ": use " + variants.map(repr).join(" or "),
  )
  let empty = (none, "", [])
  assert(title not in empty, message: "the title is missing: add title: [Your title]")
  assert(author not in empty, message: "the author is missing: add author: [Your name]")
  set page(paper: "a4", margin: margin, numbering: "1")
  set text(lang: lang)
  set text(font: ("Times New Roman", "TeX Gyre Termes", "Liberation Serif"), size: 12pt)
  // Every line is 1em high, whatever is on it. With the leading that makes
  // 20.7 pt, the same as 1.5 line spacing in Word
  set text(top-edge: 0.8em, bottom-edge: -0.2em)
  set par(leading: 8.7pt, spacing: 8.7pt, justify: justify, first-line-indent: 1.27cm)
  show heading: set text(size: 12pt)
  show heading.where(level: if variant == "thesis" { 3 } else { 2 }): set text(weight: "regular", style: "italic")
  show heading: set block(above: 8.7pt + 20.7pt, below: 8.7pt)
  title-page(title, subtitle, author, student-number)
  show par: flush-at-page-top
  if variant == "thesis" { thesis(body) } else { body }
}
