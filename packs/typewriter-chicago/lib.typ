// TypeWriter Chicago: essays and theses in the Chicago author-date style.

#import "ibid.typ": with-ibid
#import "word-count.typ": count-words
#import "sources.typ": cited-works, shared-surnames

#let margin = 2.54cm
#let variants = ("short-essay", "thesis")

/// The word for the language of the text around it.
#let translate(nl: "", en: "") = context if text.lang == "nl" { nl } else { en }

#let title-page(title, subtitle, author, student-number, words, invisible) = page(numbering: none, align(center + horizon, {
  invisible
  text(20pt, strong(title))
  if subtitle != none { parbreak() + text(16pt, subtitle) }
  parbreak() + author
  if student-number != none [#parbreak() #translate(nl: "Studentnummer", en: "Student number"): #student-number]
  [#parbreak() #translate(nl: "Aantal woorden", en: "Word count"): #words]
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

/// Prints a quotation between single marks. Quotations inside it alternate
/// between double and single marks.
#let inline-quote(marks: ("‘", "’"), inner: ("“", "”"), quotation) = {
  marks.first()
  {
    show quote.where(block: false): inline-quote.with(marks: inner, inner: marks)
    quotation.body
  }
  marks.last()
}

/// The pages in a citation as our style marks them.
#let marked-pages = regex("\u{E004}[^\u{E005}]*\u{E005}")

/// Prints marked pages with a dash: "12–14" for `@key[12-14]`.
#let pages-in-citation(marked) = marked.text.slice(3, -3).replace("-", "–")

/// Cites `works` invisibly in the order of their titles. Typst gives the letters
/// after a year (1983a, 1983b) in the order in which works are first cited.
#let cite-by-title(works) = place({
  for (key, _) in works.pairs().sorted(key: ((_, work)) => lower(work.at("title", default: ""))) {
    cite(label(key), form: none)
  }
})

/// A name in a citation as our style marks it: initials and prefix, then the
/// surname, as in "[A. de] {Koning}" with invisible characters as brackets.
#let marked-name = regex("(\u{E000}[^\u{E001}]*\u{E001}\s)?\u{E002}[^\u{E003}]*\u{E003}")

/// Prints the surname of a marked name, with a capital: "De Koning". A surname in
/// `shared` gets the initials: "A. de Koning".
#let name-in-citation(shared, marked) = {
  let parts = marked.text.split(regex("[\u{E000}-\u{E003}]"))
  let given = if parts.len() > 3 { parts.at(1) } else { "" }
  let prefix = given.split(".").last().trim()
  let initials = given.slice(0, given.len() - prefix.len()).trim()
  let surname = (prefix, parts.at(-2)).filter(part => part != "").join(" ")
  if surname in shared {
    initials + " " + surname
  } else if prefix != "" {
    upper(surname.first()) + surname.slice(1)
  } else {
    surname
  }
}

/// Leaves out the indent of a paragraph at the top of a page.
///
/// The paragraph must keep its number of lines. With one line less it could fit
/// on the page before, where it would get its indent back and need that line
/// again, without end. If needed it is therefore made slightly narrower.
#let flush-at-page-top(paragraph) = {
  let indent = paragraph.first-line-indent
  // `all` is set only by the measurement below. Asking for the position of such
  // a paragraph would cost extra passes of the layout
  if indent.amount == 0pt or indent.all { return paragraph }
  let y = paragraph.location().position().y
  // In the first pass of the layout every position is still 0
  if y == 0pt or y > margin + 1pt { return paragraph }

  let height(narrower, content) = {
    let width = page.width - 2 * margin - narrower
    measure(block(width: width, { show footnote: super[1]; content })).height
  }
  let indented = par(first-line-indent: (amount: indent.amount, all: true), paragraph.body)
  let flush = par(first-line-indent: 0pt, paragraph.body)
  let narrower = 0pt
  while narrower < indent.amount and height(narrower, flush) < height(0pt, indented) {
    narrower += 2pt
  }
  if narrower == 0pt { flush } else { pad(right: narrower, flush) }
}

#let chicago-style = read("chicago-author-date.csl")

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
  let works = cited-works(body)
  let words = sys.inputs.at("wordcount", default: count-words(body))
  let body = with-ibid(body, works)
  title-page(title, subtitle, author, student-number, words, cite-by-title(works))
  show quote.where(block: false): inline-quote
  show quote.where(block: true): quotation => block(
    above: 8.7pt + 20.7pt,
    below: 8.7pt + 20.7pt,
    pad(x: 1.27cm, quotation.body),
  )
  show figure: set block(above: 8.7pt + 20.7pt, below: 8.7pt + 20.7pt)
  show figure.where(kind: table).or(figure.where(kind: "box")): set figure.caption(position: top)
  set bibliography(style: bytes(chicago-style))
  show marked-pages: pages-in-citation
  show marked-name: name-in-citation.with(shared-surnames(works))
  // Apostrophes in a bibliography file are straight
  show bibliography: it => { show "'": "’"; it }
  // Typst leaves this command in a note as it is
  show bibliography: it => {
    show regex("\\\\emph\{[^}]*\}"): title => emph(title.text.slice(6, -1))
    it
  }
  // For a repeated group of authors Typst prints "———, and ."
  show bibliography: it => { show regex("———(, )+(and|en) \\."): "———."; it }
  // Our style always puts a full stop after a title
  show bibliography: it => { show regex("[?!]\."): end => end.text.first(); it }
  show par: flush-at-page-top
  if variant == "thesis" { thesis(body) } else { body }
}
