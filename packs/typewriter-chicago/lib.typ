// TypeWriter Chicago: essays and theses in the Chicago author-date style.

#import "ibid.typ": page-range, with-dash, with-ibid
#import "punctuation.typ": curly, with-emphasis, with-stop
#import "word-count.typ": count-words, plain
#import "sources.typ": cited-keys, listed-works, repeated, shared-surnames, with-clean-sources, year-letters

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
  // A citation has parentheses of its own, also after it became "(ibid.)"
  let complete = cited-keys(source).len() > 0 or plain(source).trim().starts-with("(")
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

/// The names at the start of an entry as our style marks them: the key, the
/// names and maybe a label such as ", red.".
#let marked-names = regex("\u{E008}[^\u{E009}]*\u{E009}[^\u{E00A}]*\u{E00A}([^\u{E00A}]*\u{E00A})?\.?")

/// Prints the names, or a 3-em dash for the keys in `repeated`.
#let names-in-bibliography(repeated, marked) = {
  let (_, key, names, ..label) = marked.text.split(regex("[\u{E008}-\u{E00A}]"))
  let is-italic = names.starts-with("\u{E00C}") and key not in repeated
  let start = if key in repeated { "———" } else {
    curly(names.replace(regex("[\u{E00C}\u{E00D}\u{E012}\u{E013}]"), "").replace(regex("(and|en) others$"), "et al."))
  }
  // The label, such as ", red.", and the full stop after it
  let rest = label.join()
  if rest == "." { rest = with-stop(start, ".").slice(start.len()) }
  if is-italic { emph(start) + rest } else { start + rest.replace(regex("\.\.$"), ".") }
}

/// Words from the bibliography file as our style marks them, maybe with the full
/// stop after them: a title in italics, a title in quotation marks, and the rest.
#let marked-italic = regex("\u{E00C}[^\u{E00D}]*\u{E00D}\.?")
#let marked-quoted = regex("\u{E010}[^\u{E011}]*\u{E011}\.?")
#let marked-words = regex("\u{E012}[^\u{E013}]*\u{E013}\.?")

/// Prints marked words with the right punctuation.
#let words-in-entry(marked, nested: false) = {
  let (_, words, stop) = marked.text.split(regex("[\u{E00C}\u{E00D}\u{E010}-\u{E013}]"))
  with-emphasis(with-stop(curly(words, nested: nested), stop))
}

/// A formula splits marked words, because it isn't text. These are the parts
/// before and after it.
#let part-before = regex("[\u{E00C}\u{E010}\u{E012}][^\u{E000}-\u{E015}]+")
#let part-after = regex("[^\u{E000}-\u{E015}]*[\u{E00D}\u{E011}\u{E013}]\u{E00A}*\.?")

/// Prints a part of marked words, in italics if the mark says so.
#let part-of-words(marked) = {
  let text = marked.text.replace(regex("[\u{E000}-\u{E015}]"), "")
  let words = text.trim(".", at: end, repeat: false)
  let is-end = marked.text.contains(regex("[\u{E00D}\u{E011}\u{E013}]"))
  let words = if is-end and text.ends-with(".") { with-stop(curly(words), ".") } else { curly(text) }
  if marked.text.contains(regex("[\u{E00C}\u{E00D}]")) { emph(words) } else { words }
}

/// The day of an article as our style marks it, with the punctuation around it.
#let marked-day = regex("(, | \\(| )?\u{E014}[^\u{E015}]*\u{E015}\\)?(\.|, )?")

/// Prints the day, or nothing if only the year is known. Then the full stop or
/// comma after it stays only if there is something else before it.
#let day-in-entry(marked) = {
  let (before, day, after) = marked.text.split(regex("[\u{E014}\u{E015}]"))
  if day.trim() != "" { return before + day.trim() + after }
  if before in ("", " ") { after.replace(regex("[.,]"), "") } else { after.trim(")") }
}

/// The key of a work, which our style prints after the year.
#let marked-key = regex("\u{E006}[^\u{E007}]*\u{E007}")

/// The pages in a citation as our style marks them.
#let marked-pages = regex("\u{E004}[^\u{E005}]*\u{E005}")

/// Prints marked pages with a dash: "12–14" for `@key[12-14]`.
#let pages-in-citation(marked) = { show page-range: with-dash; marked.text.slice(3, -3) }

/// Cites `works` invisibly in the order of the bibliography, which Typst takes
/// over from the first citations.
#let cite-in-order(works) = place({
  for key in works.keys() { cite(label(key), form: none) }
})

/// A name in a citation as our style marks it: initials and prefix, then the
/// surname, as in "[A. de] {Koning}" with invisible characters as brackets.
#let marked-name = regex("(\u{E000}[^\u{E001}]*\u{E001}\s)?\u{E002}[^\u{E003}]*\u{E003}")

/// The words "and others" after marked names, which .bib files have for "et al.".
#let marked-others = regex("(and|en) [\u{E002}\u{E012}]others[\u{E003}\u{E013}]\.?")

/// Prints the surname of a marked name without its suffix, such as "Jr.", and with
/// a capital: "De Koning". A surname in
/// `shared` gets the initials: "A. de Koning".
#let name-in-citation(shared, suffixes, marked) = {
  let parts = marked.text.split(regex("[\u{E000}-\u{E003}]"))
  let given = if parts.len() > 3 { parts.at(1) } else { "" }
  let prefix = given.split(".").last().trim()
  let initials = given.slice(0, given.len() - prefix.len()).trim()
  let family = parts.at(-2)
  let suffix = suffixes.find(suffix => family.ends-with(" " + suffix))
  if suffix != none { family = family.slice(0, -suffix.len() - 1) }
  let surname = (prefix, family).filter(part => part != "").join(" ")
  if surname in shared {
    initials + " " + curly(surname)
  } else if prefix != "" {
    curly(upper(surname.first()) + surname.slice(1))
  } else {
    curly(surname)
  }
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
#let chicago(lang: "nl", variant: "short-essay", title: none, subtitle: none, author: none, student-number: none, justify: false, body) = {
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
  let body = with-clean-sources(body)
  let works = listed-works(body)
  let words = sys.inputs.at("wordcount", default: count-words(body))
  let body = with-ibid(body, works)
  title-page(title, subtitle, author, student-number, words, cite-in-order(works))
  // Next to another citation it would leave "(; Okely 1983)". The title page
  // already cites these works for the bibliography
  show cite.where(form: none): it => if str(it.key) not in works { it }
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
  // For what the rules below miss, because a formula splits the text
  show regex("\u{E008}[^\u{E009}]*\u{E009}|[\u{E000}-\u{E015}]"): none
  show part-before: part-of-words
  show part-after: part-of-words
  show marked-italic: marked => emph(words-in-entry(marked))
  show marked-quoted: words-in-entry.with(nested: true)
  show marked-words: words-in-entry
  show marked-day: day-in-entry
  show marked-names: names-in-bibliography.with(())
  show bibliography: it => { show marked-names: names-in-bibliography.with(repeated(works)); it }
  let letters = year-letters(works)
  show marked-key: key => letters.at(key.text.slice(3, -3), default: "")
  // This form of a citation has no key
  show cite.where(form: "year"): it => it + letters.at(str(it.key), default: "")
  show marked-pages: pages-in-citation
  let suffixes = works.values().map(work => work.people.map(one => one.suffix)).flatten().filter(it => it != "")
  show marked-name: name-in-citation.with(shared-surnames(works), suffixes)
  show marked-others: "et al."
  if variant == "thesis" { thesis(body) } else { body }
}
