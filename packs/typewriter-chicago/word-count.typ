// Counts the words of a text.

/// The text of `it`, with spaces between separate parts.
#let plain(it) = {
  if type(it) == array { return it.map(plain).join() }
  if type(it) != content { return "" }
  if it.has("text") { return it.text }
  let parts = it.fields().values().map(plain).join()
  if parts == none { " " } else { parts }
}

/// The number of words in `body`: pieces between spaces with a letter or digit.
#let count-words(body) = plain(body).split().filter(word => word.contains(regex("[\p{L}\p{N}]"))).len()
