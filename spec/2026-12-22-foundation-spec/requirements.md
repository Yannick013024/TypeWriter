# Requirements: foundation

## Context

Phase 1 of the [roadmap](../roadmap.md). The repository holds only the constitution so far. This phase delivers an empty app that builds on macOS and Linux, the brand assets, and the TypeWriter Chicago style pack as a standalone Typst package. The "reference guide" is the style guide named in [mission.md](../mission.md); its name may not appear outside `spec/`.

## In scope

| ID | Requirement | Details for this phase |
|---|---|---|
| R-001 | The project MUST run the full test suite on every pull request into developer and main. | One workflow runs on every pull request, whatever its target branch, so feature and spec branches are covered too. A failing test gives a red check. The check is required for merging into `developer` and `main`. |
| R-002 | The TypeWriter Chicago pack MUST compile without TypeWriter. | A CI job with only Typst CLI 0.15.1, the pack and the bundled fonts compiles both variants. |
| R-003 | The repository MUST NOT contain CAOS or Radboud names outside `spec/`. | A script checks tracked file names and contents, ignoring case. It reads the names from a file in `spec/`, so the script itself stays clean. |

The acceptance criteria of P1.1, P1.2 and P1.3 in the roadmap also apply. The details below fill the gaps they leave.

### P1.1 Skeleton

- App ID `io.github.Yannick013024.TypeWriter`, window title `TypeWriter`, macOS 14 on arm64, Linux x86_64.
- The window shows the app name and the version returned by a Rust function. If the bridge fails, it shows a readable error instead of a blank window.
- Crates: the 13 listed in tech-stack.md. `tw-bridge/src/api/` has one module for each of the other 12 areas. Only `platform` has functions in this phase.
- `settings.toml` is created on first launch in the app data directory, with these keys:

| Key | Default | Allowed |
|---|---|---|
| `version` | `1` | integer |
| `theme` | `"system"` | `system`, `light`, `dark` |
| `seed-color` | `"system"` | `system` or `#RRGGBB` |
| `language` | `"system"` | `system`, `en`, `nl` |
| `log-level` | `"info"` | `info`, `debug` |
| `beta-updates` | `false` | boolean |
| `git-enabled` | `false` | boolean |
| `editing-mode` | `"unset"` | `unset`, `visual`, `source` |
| `recent-projects` | `[]` | list of paths |
| `[shortcuts]` | empty | command ID = shortcut |

- Error handling for `settings.toml`:
  - Unknown keys and comments survive a write.
  - An invalid value falls back to that key's default. Reading never changes the file.
  - A file that is not valid TOML is renamed to `settings.toml.invalid`, with a number added if that name exists. The app then starts with defaults.
  - A file with a newer `version` is read where possible and never overwritten.
  - If the directory is not writable, the app starts with defaults and shows an error.
  - Writes are atomic: temporary file, fsync, rename.

### P1.2 Branding

- Logo: one rounded square, soft-shaped typewriter key with depth and the letter T (sketch D). Brand seed colour: deep teal `#006465`.
- The programmer picks from at least three sketches, shown at 512, 32 and 16 px on light and dark backgrounds.

### P1.3 TypeWriter Chicago

- Package `typewriter-chicago` 1.0.0. Default language Dutch; `lang: "en"` switches to English. The language decides words such as *Inhoudsopgave*/*Contents*, *Tabel*/*Table*, *Bron:*/*Source:*, *Uit:*/*In:* and *en*/*and*. *Et al.* and *ibid.* are the same in both.
- Page: A4 with 2.54 cm margins. Lines are 20.7 pt apart, which equals 1.5 line spacing in Word for 12 pt Times New Roman. The title page has no page number but counts as page 1.
- Headings: short essay level 1 bold and level 2 italic; thesis level 1 chapter bold, level 2 section bold, level 3 italic.
- Quotes: `#quote[…]` prints single quotes, nested quotes print double. `#quote(block: true)[…]` prints an indented block without quote marks.
- *Ibid.* is used when a citation stands alone and the previous citation, also standing alone, is to the same work. Next to another citation the full form is used. This also holds with the author in the sentence: "Okely (ibid., 84)".
- Every paragraph is indented except the first one after a heading, so also the first one after a block quote or an illustration.
- A book without an author, editor or translator is cited by its title.
- Works by the same author in the same year get a, b, c in alphabetical order of title.
- Article titles in the bibliography have double quotes, as in the reference guide's examples. A DOI is printed as `doi:…`. An access date is printed when the entry has one.
- Without `sys.inputs.wordcount`, the pack counts words itself. Headings, footnotes and the text in boxes count. Captions, source lines, the sources of quotations, table contents, citations, bibliography, table of contents and front page do not.
- Errors: an unknown variant or a missing title or author stops compilation with a message that names the problem. A missing subtitle or student number leaves out that line.

## Out of scope

- Coverage gates, golden tests, `cargo deny`, benchmarks, build artifacts and Dependabot (P2.1).
- Opening projects, compiling inside the app, themes, menus and settings screen (P2.2, P2.3).
- Log files and crash reports (P2.4). Font notices in the app (P3.6).
- Checker rules in the pack's manifest (P4.2). Flatpak and DMG (P3.8).
- The guide's advice on writing style and argument. The conformance checklist covers only layout and citations.

## Decisions

| Decision | Why | Rejected alternative |
|---|---|---|
| The programmer decided: Linux is checked in CI on virtual X11 and Wayland screens, with a screenshot | No Linux machine is needed | Own Linux machine; virtual machine on the Mac (ARM, while the app targets x86_64) |
| The programmer decided: a red test check blocks merging into `developer` and `main` | A red check that can be ignored protects little | Only showing the check |
| The programmer decided: typewriter key with T, deep teal | Readable at 16 px; distinct from Word blue and from warning colours | Typewriter with paper; T with cursor; violet, ink blue, terracotta |
| The programmer decided on 2026-12-22: the key is a rounded square with depth (sketch D), not round | Chosen from four sketches; close to the shape of macOS icons | Flat round key with ring; scalloped key; round key with light top |
| The programmer decided: Dutch is the pack's default language | Matches the reference guide and the first users | English |
| The programmer decided: where the pack has a choice, it follows the reference guide. So *ibid.* also with the author in the sentence, an indent after block quotes and illustrations, and words in boxes count | The guide makes no exception for these cases | *Ibid.* only in parentheses; no indent; boxes left out like tables |
| The programmer decided: a book without an author is cited by its title | The guide replaces an author by an organisation only for newspapers, websites and blogs, and refers to the 17th edition for the rest | Citing by publisher |
| The programmer decided: the bibliography skips a leading "The", "De" or "Het" when sorting, so The Guardian is under G | As in the 17th edition; the guide has no rule for it | Sorting newspapers and organisations under their article |
| The programmer decided: footnotes count as words, captions do not | Footnotes are the writer's own argument | Counting both; counting neither |
| The programmer decided: if "no indent at the top of a page" is unstable in long documents, only that rule is dropped | Typst has no setting for it; the workaround reads the page position | Blocking the phase on this rule |
| A citation style file written for this project | Typst's built-in style is the 18th edition, without 3-em dash or place of publication. The public 17th edition file has a share-alike licence and also differs from the guide | Built-in style; adapting the public file |
| *Ibid.* is produced by the template, not the citation style | In a test, Typst added wrong year letters (1997a) when the style produced *ibid.* | *Ibid.* in the style file |
| The starter documents pass the bibliography as file contents: `bibliography(read("references.bib", encoding: none))` | The pack needs the titles to assign a and b in title order; Typst itself assigns them in order of citation | Leaving the order to Typst |
| Bridge build through Native Assets, with Cargokit as fallback | No CocoaPods and no copied build code; the bridge's documentation calls it possibly the preferred way in the future | Cargokit as first choice |
| Pack tests use the Typst CLI, not the app's core | The core can't compile documents until P2.2, and this also proves R-002 | Waiting for P2.2 |
| Flutter stays at 3.50.3 | Pinned in the constitution | 3.50.4, released on 2026-12-21 |
