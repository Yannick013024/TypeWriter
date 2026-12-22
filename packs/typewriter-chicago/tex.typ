// Reads values from a .bib file, which are written in TeX.

#let accents = (
  "`": "\u{300}", "'": "\u{301}", "^": "\u{302}", "~": "\u{303}", "=": "\u{304}", "u": "\u{306}", ".": "\u{307}",
  "\"": "\u{308}", "r": "\u{30A}", "H": "\u{30B}", "v": "\u{30C}", "d": "\u{323}", "c": "\u{327}", "k": "\u{328}",
)
#let letters = (
  ss: "ß", o: "ø", O: "Ø", l: "ł", L: "Ł", ae: "æ", AE: "Æ", oe: "œ", OE: "Œ", aa: "å", AA: "Å", i: "i", j: "j",
)

/// Plain text for a value in TeX: "Müller" for "M{\"u}ller".
#let without-tex(text) = {
  let accented(found) = found.captures.last() + accents.at(found.captures.first())
  text
    .replace(regex("\\\\(ss|o|O|l|L|ae|AE|oe|OE|aa|AA|i|j)(\{\}|\s+|\b)"), found => letters.at(found.captures.first()))
    .replace(regex("\\\\([`'^~=.\"])\s*\{?(\p{L})"), accented)
    .replace(regex("\\\\([urHvdck])(?:\s*\{|\s+)(\p{L})"), accented)
    .replace(regex("\\\\\p{L}+\s*|[{}\\\\]"), "")
    .replace(regex("[~\s]+"), " ")
    .normalize(form: "nfc")
    .trim()
}

/// `text` for comparing: without capitals, accents and punctuation.
#let fold(text) = {
  for (letter, plain) in (("ß", "ss"), ("ø", "o"), ("ł", "l"), ("æ", "ae"), ("œ", "oe"), ("đ", "d")) {
    text = lower(text).replace(letter, plain)
  }
  text.normalize(form: "nfd").replace(regex("[^\p{L}\p{N}\s]"), "").trim()
}

/// Splits `text` at `pattern`, except inside braces.
#let split-at-top(text, pattern) = {
  let pieces = ()
  let depth = 0
  let start = 0
  for mark in text.matches(regex("\\\\.|[{}]|" + pattern)) {
    if mark.text == "{" { depth += 1 } else if mark.text == "}" { depth -= 1 } else if depth == 0 and not mark.text.starts-with("\\") {
      pieces.push(text.slice(start, mark.start))
      start = mark.end
    }
  }
  pieces + (text.slice(start),)
}
