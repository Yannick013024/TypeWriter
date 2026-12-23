// Splits the names of people by the same rules as Typst.

#import "tex.typ": split-at-top, without-tex

/// Words before a surname that don't count when sorting, as Typst has them.
/// Copied from Typst 0.15.1: `tests/entries.rs` must pass on every Typst update.
#let single-prefixes = "'t a ab af al am ap auf bar ben bin d' da dai dal dall' dalla dalle de de' degli dei del dela dell' della delle dello den der des di do dos du e el en et fan filho fitz grosse große i ibn in l' la las le li lo los m' mac mc n' no ní o och of saint sainte san sant santa santo st ste t' te ten ter thoe tot van vande vanden vander ver vom von y z ze zu zum zur à é ó"
#let prefixes = single-prefixes.split(" ") + (
  "auf der", "de la", "de las", "de los", "op de", "und der", "van de", "van den", "van der", "van het", "von den", "von der", "von und zu",
)

/// A person. `name` is the surname without its prefix, for sorting.
#let person-from(prefix, surname, given, suffix: "") = {
  // Both are printed as a curly apostrophe
  let (prefix, surname, given) = (prefix, surname, given).map(name => name.replace("'", "’"))
  let words = surname.split(" ")
  // Without another name it is an organisation, which keeps its article
  let counts = if prefix == "" and given == "" { () } else { range(1, words.len()).rev() }
  let count = counts.find(count => lower(words.slice(0, count).join(" ")).replace("’", "'") in prefixes)
  (
    surname: (prefix, surname).filter(part => part != "").join(" ", default: ""),
    name: words.slice(if count == none { 0 } else { count }).join(" "),
    given: given,
    suffix: suffix,
    initials: given.matches(regex("(?:^|[\s-])(\p{Lu})")).map(found => found.captures.first() + ".").join(default: ""),
  )
}

/// Plain text for `words` in TeX.
#let plain(words) = without-tex(words.join(" ", default: ""))

/// The prefix and surname in "van der Berg". The surname starts after the last
/// word without a capital. Words in braces count as one without a capital.
#let split-surname(text) = {
  let words = split-at-top(text.trim(), "\\s+")
  let small = words.map(word => word.starts-with("{") or without-tex(word).contains(regex("^\p{Ll}")))
  let start = if false not in small {
    words.len() - 1
  } else if true in small {
    words.len() - small.rev().position(is-small => is-small)
  } else {
    0
  }
  (plain(words.slice(0, start)), plain(words.slice(start)))
}

/// A person in a .bib file: "van der Berg, Jan", "Berg, Jr., Jan", "Jan van der
/// Berg" or "family=Berg, given=Jan, prefix=van der".
#let person(text) = {
  let parts = split-at-top(text.trim(), ",")
  if parts.first().contains(regex("^\s*[\w-]+\s*=")) {
    let named = parts.map(part => part.split("=").map(without-tex)).map(part => (part.first(), part.last())).to-dict()
    return person-from(named.at("prefix", default: ""), named.at("family", default: ""), named.at("given", default: ""), suffix: named.at("suffix", default: ""))
  }
  if parts.len() > 1 {
    let (prefix, surname) = split-surname(parts.first())
    if parts.len() == 2 { return person-from(prefix, surname, without-tex(parts.last())) }
    return person-from(prefix, surname, without-tex(parts.slice(2).join(",")), suffix: without-tex(parts.at(1)))
  }
  // Here words in braces count as words with a capital
  let words = split-at-top(text.trim(), "\\s+")
  let small = words.map(word => not word.starts-with("{") and not without-tex(word).contains(regex("^\p{Lu}")))
  let last = words.len() - 1
  let prefix = small.position(is-small => is-small)
  if prefix == none { return person-from("", plain(words.slice(last)), plain(words.slice(0, last))) }
  // The surname starts after the last small word that has a capital after it
  let before = range(prefix, last).rev().find(index => small.at(index) and not small.at(index + 1))
  let start = if before == none { last } else { before + 1 }
  person-from(plain(words.slice(prefix, start)), plain(words.slice(start)), plain(words.slice(0, prefix)))
}
