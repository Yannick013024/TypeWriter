# TypeWriter Chicago

A Typst template for essays and theses in the author-date style of The Chicago
Manual of Style, 17th edition. It comes with TypeWriter and also works in every
other tool that uses Typst. It was tested with Typst 0.15.1.

- **Short essay** (`short-essay`): title page and text, no table of contents.
- **Thesis** (`thesis`): also a table of contents, numbered chapters and
  sections, and every chapter on a new page.

The default language is Dutch. Use `lang: "en"` for English.

## Write your first essay

You need [Typst](https://github.com/typst/typst#installation) and a text editor,
such as VS Code. The commands are for the Terminal on macOS. On Linux, use the
folder from the table under [Use it in other Typst tools](#use-it-in-other-typst-tools).

**1. Install the template, once.** Run this in the folder of the TypeWriter
project. Run it again to update the template.

```sh
mkdir -p "$HOME/Library/Application Support/typst/packages/local/typewriter-chicago/1.0.0"
rsync -a --delete --exclude tests packs/typewriter-chicago/ "$HOME/Library/Application Support/typst/packages/local/typewriter-chicago/1.0.0/"
```

**2. Make the essay.** This creates a folder `my-essay` in your documents.

```sh
cd ~/Documents
typst init @local/typewriter-chicago:1.0.0 my-essay
```

In that folder, `short-essay.typ` is your essay and `references.bib` holds your
sources. `thesis.typ` is the start of a thesis; you can delete it.

**3. See the PDF while you write.** This opens the PDF and updates it every time
you save. Press Control-C to stop.

```sh
typst watch my-essay/short-essay.typ --open
```

Typst warns about `unknown font family` for TeX Gyre Termes and Liberation Serif.
That is fine: they are only used on computers without Times New Roman.

**4. Fill in the title page.** Open `short-essay.typ` in your editor and change
the text between the square brackets. Remove a line that you don't need, such as
`subtitle`. Add `lang: "en",` for an essay in English.

**5. Write.** Replace the example text with your own:

```typ
= Introduction

A blank line starts a new paragraph.

This is the second paragraph, with *bold* and _italic_ words. A footnote goes
right after the word.#footnote[Like this one.]

= Eating together

Pollan calls this #quote[a short quotation] @pollan[99-100].
```

`=` makes a heading and `==` a smaller one.

**6. Add your sources.** Every source is an entry in `references.bib`. In Google
Scholar, choose Cite and then BibTeX, and copy the text into the file. You can
also type an entry yourself:

```bib
@book{okely,
  author    = {Okely, Judith},
  date      = {1983},
  title     = {The Traveller-Gypsies},
  publisher = {Cambridge University Press},
  location  = {Cambridge},
}
```

The word after the first brace is the name of the source. Type `@okely` in your
essay to cite it, or `@okely[80-86]` with pages. The bibliography follows by
itself and only lists the sources that you cite. Keep the last line of
`short-essay.typ`, which makes it. [Citations](#citations) shows all other forms.

**7. Hand it in.** The finished PDF is `my-essay/short-essay.pdf`.

## Use it in other Typst tools

1. Copy this folder to the folder for local Typst packages, as
   `typewriter-chicago/1.0.0`:

   | System | Folder |
   |---|---|
   | macOS | `~/Library/Application Support/typst/packages/local/` |
   | Linux | `~/.local/share/typst/packages/local/` |
   | Windows | `%APPDATA%\typst\packages\local\` |

2. Start a new document: `typst init @local/typewriter-chicago:1.0.0 my-essay`
3. Compile it: `typst compile my-essay/short-essay.typ`. For a thesis, use
   `thesis.typ`.

In an online editor without local packages, upload this folder next to your
document and import `typewriter-chicago/lib.typ` instead.

The text is set in Times New Roman. If you don't have it, install TeX Gyre Termes
or Liberation Serif; both are free. Typst warns about a missing Times New Roman,
which you can ignore then.

## Settings

```typ
#import "@local/typewriter-chicago:1.0.0": chicago, illustration

#show: chicago.with(
  title: [Travel and Rules],
  author: [Sam Example],
  lang: "en",
)
```

| Setting | Default | Meaning |
|---|---|---|
| `title`, `author` | required | On the title page |
| `subtitle`, `student-number` | none | On the title page, if given |
| `variant` | `"short-essay"` | Or `"thesis"` |
| `lang` | `"nl"` | Or `"en"` |
| `justify` | `false` | `true` for straight right edges |

## Citations

End your document with the bibliography, in exactly this form. The template reads
the file itself for "ibid.", for the letters in 1983a and 1983b, for the initials
of authors with the same surname and for the order of the bibliography. With only
a file name it gives an error. A `.yml` file works too.

```typ
#bibliography(read("references.bib", encoding: none))
```

| You type | You get |
|---|---|
| `@okely[80-86]` | (Okely 1983, 80–86) |
| the same work again: `@okely[82]` | (ibid., 82) |
| again, with the name: `#cite(<okely>, form: "prose", supplement: [84])` | Okely (ibid., 84) |
| `#cite(<guardian>, form: "prose", supplement: [1])`, an article without an author | *The Guardian* (2016, 1) |
| `(#cite(<okely>, form: "year", supplement: [80-86]))` | (1983, 80–86), for a sentence that already names Okely |
| `@okely @moss` | (Okely 1983; Moss 2011) |
| `#cite(<okely>, form: "prose", supplement: [3])` | Okely (1983, 3) |
| `(Smith in Moss 2011, 27)#cite(<moss>, form: none)` | (Smith in Moss 2011, 27), with Moss in the bibliography |

Some sources need a certain form in the `.bib` file:

| Source | Form |
|---|---|
| Newspaper article | `@article` with the full `date` and without `volume` |
| Article without an author | Leave out `author`; the newspaper takes its place |
| Book without an author | Leave out `author`, `editor` and `translator`; the title takes their place |
| Review | `@article` with `note = {Review of \emph{Title}, by Name}` |
| Edited book | `@collection` or `@book` with `editor` |
| Entry in an encyclopedia | `@incollection` with `booktitle` |
| Report | `@report` with `institution` |
| Paper in a book of papers | `@inproceedings` with `booktitle` and `pages` |
| Website of an organisation | `@online` with `organization` and without `author` |
| Thesis | `@thesis` with `type = {PhD diss.}` and `institution` |
| Conference paper | `@inproceedings` with `eventtitle = {the annual meeting}`, `venue` and `eventdate` |
| Conference of several days | `@unpublished` with the whole line in `note` |
| Website or video | `@online` with `url`, and details in `note` |
| Classic | `@book` with `note = {(1922)}` for the original year |
| Date of access | `urldate`, which needs a `url` too, also next to a `doi` |
| Organisation as author | Double braces: `author = {{World Bank}}` |
| More authors than you want to list | `author = {Moss, Kim and others}` gives "et al." |

Articles leave out `publisher` and `location`, which exports of Google Scholar and
Zotero often have. Theses only show their kind and university.

Typst stops with an error at some files. Change them like this:

| In the file | Use |
|---|---|
| `year = {n.d.}` or `year = {in press}` | Leave out `year`, and put the words in `note` if you need them |
| `year = {c1999}` | `date = {1999~}` |
| `@string(name = "…")` | `@string{name = "…"}` |
| `@preamble` with parts joined by `#` | Leave it out |

The bibliography is sorted by surname without its prefix. An article such as
"The" or "De" at the start of a title or the name of an organisation doesn't
count either. A mistake in the file, or an entry without any name or title, gives
an error that names the entry.

Type a name with a prefix as `Van 't Hof, Kim`, with the surname first. In
`Kim Van 't Hof`, Typst takes a prefix with a capital as part of the first name.
Write `'t` with a small letter: `VAN 'T HOF, Kim` is sorted and printed under T.
If you split a name into fields in a `.yml` file, `Van 't` goes in `prefix`.

## Quotations and illustrations

```typ
#quote[A short quotation] gets single quotation marks.

#quote(block: true)[A long quotation gets a block of its own.]

#quote(block: true, attribution: [@moss[33]])[This one shows its source.]

#illustration(table(columns: 2)[a][b], title: [Meals], source: [@okely[9]]) <meals>
#illustration(image("map.png"), title: [The region], copied-from: [@moss[Map 2, 14]])
#illustration(kind: "box", title: [Method])[Text in a frame.]

See @meals.
```

Leave a blank line after a block quotation or illustration to start a new
paragraph, which is indented. Without the blank line the text continues the
paragraph and starts at the margin.

`source` is for your own work based on others and prints "Source:"; `copied-from`
prints "In:". Tables, boxes and figures have their own numbers. If a table is
inside something else, such as `align`, add `kind: table`. Between a name in
the sentence (`form: "prose"`) and another work in a source line, type "and" or a
semicolon yourself. Directly after `#cite(…)` type the semicolon twice, because the
first one ends the code.

## Word count

The title page shows the number of words in the text, headings, footnotes and
boxes. Titles and source lines of illustrations, sources of quotations, tables,
citations and the bibliography don't count. An editor can pass its own count with
`--input wordcount=1234`.

## Limits

- The template reads the text as you typed it. It can't see inside `context` or
  `layout`: a citation there, and the first one after it, is always complete. A
  work that is cited only there gets no letter after its year and comes at the end
  of the bibliography. Words there don't count, and a paragraph that starts with
  one after a block quotation isn't indented.
- *Ibid.* doesn't see a rule such as `#set cite(form: "prose")`: a repeated
  `@okely[4]` is then "(ibid., 4)" and not "Okely (ibid., 4)".
- Two works by the same author without a year have the same citation.
- A repeated author with a formula in the name isn't replaced by a dash.
- A tie after `'t` in the name of an author isn't read: `Van 't~Hof, Kim` is sorted
  and printed under T. Type a space there.
- Citations in tables and illustrations are always complete too.
- Kinds of sources that this page doesn't name, such as `@manual`, look like an
  article: the title is between quotation marks.
- The known deviations from the style guide are in the conformance checklist of
  the TypeWriter project.

## Licence

Apache 2.0, see the TypeWriter project. The citation style in
`chicago-author-date.csl` was written for this template.
