// TypeWriter Chicago: essays and theses in the Chicago author-date style.

#import "ibid.typ": pages-of, with-ibid, with-pages
#import "indent.typ": with-indents
#import "marks.typ": print-marked-parts
#import "sources.typ": cited-keys, listed-works, with-clean-sources
#import "word-count.typ": count-words, plain

#let margin = 2.54cm
#let variants = ("short-essay", "thesis")

/// The values of a setting that has nothing to print.
#let empty = (none, "", [])

/// The word for the language of the text around it.
#let translate(nl: "", en: "") = context if text.lang == "nl" { nl } else { en }

#let title-page(title, subtitle, author, student-number, words, invisible) = page(numbering: none, align(center + horizon, {
  invisible
  text(20pt, strong(title))
  if subtitle not in empty { parbreak() + text(16pt, subtitle) }
  parbreak() + author
  if student-number not in empty [#parbreak() #translate(nl: "Studentnummer", en: "Student number"): #student-number]
  [#parbreak() #translate(nl: "Aantal woorden", en: "Word count"): #words]
}))

/// What a thesis has on top of an essay.
#let thesis(body) = {
  // Chapters and sections have numbers, subsections don't
  set heading(numbering: "1.1")
  show heading.where(level: 3): set heading(numbering: none)
  show heading.where(level: 1): it => pagebreak(weak: true) + it
  outline()
  pagebreak(weak: true)
  body
}

/// The source of a quotation, in parentheses.
#let quotation-source(quotation) = {
  let source = quotation.attribution
  if source == none { return }
  if type(source) == label { return [ #cite(source)] }
  // A citation has parentheses of its own, also after it became "(ibid.)", but a
  // year has none
  let is-year = source.func() == cite and source.at("form", default: none) == "year"
  let complete = (cited-keys(source).len() > 0 and not is-year) or plain(source).trim().starts-with("(")
  if complete [ #source] else [ (#source)]
}

/// Prints a quotation between single marks. Quotations inside it alternate
/// between double and single marks.
#let inline-quote(marks: ("‘", "’"), inner: ("“", "”"), quotation) = {
  marks.first()
  {
    show quote.where(block: false): inline-quote.with(marks: inner, inner: marks)
    quotation.body
  }
  marks.last()
  quotation-source(quotation)
}

/// Cites `works` invisibly in the order of the bibliography, which Typst takes
/// over from the first citations.
#let cite-in-order(works) = place({
  for key in works.keys() { cite(label(key), form: none) }
})

#let chicago-style = read("chicago-author-date.csl")

/// The style for only the name in a citation, whatever it is.
#let name-style = bytes(chicago-style.replace(
  regex("(?s)<citation>.*</citation>"),
  "<citation><layout><text macro=\"author-short\"/></layout></citation>",
))

/// A citation with only the name, or with the name in the sentence: "The
/// Guardian (2016, 1)". Typst itself prints only authors and editors this way, and
/// would join them with a citation next to them.
#let name-in-sentence(works, it) = {
  let work = works.at(str(it.key), default: none)
  if work == none { return it }
  // The empty spaces keep the name out of the parentheses of a citation next to it.
  // Without its own form it would take the one in a set rule
  h(0pt) + cite(it.key, form: "normal", style: name-style) + h(0pt)
  if it.form == "author" { return }
  let year = if work.year != none { cite(it.key, form: "year", supplement: none) }
  let pages = pages-of(it)
  if year != none [ (#with-pages(year, pages))] else if pages != none [ (#with-pages(none, pages))]
}

/// Citations in a source line have no parentheses: "Bron: Okely 1983".
#let without-parentheses(credit) = {
  let citation = "<layout prefix=\"(\" suffix=\")\""
  assert(citation in chicago-style)
  set cite(style: bytes(chicago-style.replace(citation, "<layout")))
  credit
}

/// A table, box or figure with a title and a source line. Use `kind: "box"` for
/// text in a frame, `source` for your own work based on others, and `copied-from`
/// for an illustration that you took over.
#let illustration(body, kind: auto, title: none, source: none, copied-from: none) = {
  let credit = if copied-from != none [#translate(nl: "Uit", en: "In"): #copied-from] else if source != none [#translate(nl: "Bron", en: "Source"): #source]
  if credit != none { credit = without-parentheses(credit) }
  let is-box = kind == "box"
  let is-figure = not is-box and kind != table and body.func() != table
  if is-box { body = rect(width: 100%, inset: 8.7pt, align(left, body)) }
  figure(
    if is-figure or credit == none { body } else { body + credit },
    kind: if is-box { "box" } else if is-figure { image } else { table },
    supplement: if is-box { translate(nl: "Kader", en: "Box") } else { auto },
    caption: if is-figure and credit != none { title + linebreak() + credit } else { title },
  )
}

/// The template. Use it with `#show: chicago.with(…)`.
#let chicago(lang: "nl", variant: "short-essay", title: none, subtitle: none, author: none, student-number: none, justify: false, body) = {
  assert(
    variant in variants,
    message: "unknown variant " + repr(variant) + ": use " + variants.map(repr).join(" or "),
  )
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
  let body = with-clean-sources(body)
  let works = listed-works(body)
  let words = sys.inputs.at("wordcount", default: count-words(body))
  let body = with-indents(with-ibid(body, works))
  title-page(title, subtitle, author, student-number, words, cite-in-order(works))
  // Next to another citation it would leave "(; Okely 1983)". The title page
  // already cites these works for the bibliography
  show cite.where(form: none): it => if str(it.key) not in works { it }
  show cite.where(form: "author").or(cite.where(form: "prose")): name-in-sentence.with(works)
  show quote.where(block: false): inline-quote
  show quote.where(block: true): quotation => block(
    above: 8.7pt + 20.7pt,
    below: 8.7pt + 20.7pt,
    pad(x: 1.27cm, quotation.body + quotation-source(quotation)),
  )
  show figure: it => {
    set block(spacing: 8.7pt)
    block(above: 8.7pt + 20.7pt, below: 8.7pt + 20.7pt, width: 100%, it)
  }
  show figure.where(kind: table).or(figure.where(kind: "box")): set figure.caption(position: top)
  set bibliography(style: bytes(chicago-style))
  show: print-marked-parts.with(works)
  // Typst leaves out the pages after a year. This rule goes before
  // those above, which would put the letter of the year after the pages too.
  // Without `supplement: none` the inner citation would take the pages in a set
  // rule, and match this rule again
  show cite.where(form: "year"): it => {
    if pages-of(it) == none { it } else { with-pages(cite(it.key, form: "year", supplement: none), it.supplement) }
  }
  if variant == "thesis" { thesis(body) } else { body }
}
