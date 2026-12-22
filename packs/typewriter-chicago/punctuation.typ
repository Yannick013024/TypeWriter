// Punctuation in the values of a bibliography file.

/// `text` with curly quotation marks and apostrophes. With `nested`, double
/// marks become single, because the text itself is between double marks.
#let curly(text, nested: false) = {
  let opened(mark) = found => found.captures.first() + mark
  let text = text
    .replace("``", "“")
    .replace("''", "”")
    // Dutch words that start with an apostrophe, and years
    .replace(regex("(^|[\s(“‘])'(t|s|n|k|m|r|\d\d)\b"), found => found.captures.join("’"))
    .replace(regex("(^|[\s(\[/–—'])\""), opened("“"))
    .replace(regex("(^|[\s(\[/–—“])'"), opened("‘"))
    .replace("\"", "”")
    .replace("'", "’")
  if nested { text.replace("“", "‘").replace("”", "’") } else { text }
}

/// `text` followed by `stop`, a full stop or nothing. A text that already ends a
/// sentence gets no second one: "Why Walk?", "Wait...", "Penguin Inc.".
#let with-stop(text, stop) = if text.contains(regex("[.?!…][’”}]*$")) { text } else { text + stop }

/// `text` with the parts in \emph{…} in italics. Typst leaves that command in
/// some fields as it is.
#let with-emphasis(text) = {
  let rest = 0
  for part in text.matches(regex("\\\\(?:emph|textit)\{([^}]*)\}")) {
    text.slice(rest, part.start)
    emph(part.captures.first())
    rest = part.end
  }
  text.slice(rest)
}
