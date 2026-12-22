# TypeWriter: Mission

> Part of the project constitution. See also [tech-stack.md](tech-stack.md) and [roadmap.md](roadmap.md).
> Last updated: 2026-12-22

## In one sentence

TypeWriter is a free, open-source, native Typst editor for macOS and Linux with a Material 3 Expressive interface that lets students and academics write documents that automatically follow their style guide, by editing either the Typst source or an editable preview side by side.

## Why we are building this

Students lose marks, and hours, on formatting and referencing rules that have nothing to do with the content of their work. A typical faculty style guide (for example the CAOS Quick Style Guide used as our reference case) prescribes a title page with title, author, student number and word count; 12 pt Times New Roman at 1.5 line spacing; bold headings at body size with a blank line before; first-line paragraph indents except after a heading; single British quotation marks; block quotes from 40 words; Chicago author-date citations with *ibid.*, a 3-em dash for repeated authors and a hanging-indent bibliography; tables captioned above and figures below; and writing rules such as "avoid the passive voice", "don't use *men* or *je*" and "spell out abbreviations on first use".

Today students apply these rules by hand in Word or Google Docs and check them by rereading. LaTeX can automate layout but is too hard for most. Typst is far easier and its web editor (typst.app) is good, but it runs in a browser, needs an account and an internet connection, and knows nothing about a student's style guide: nobody checks the writing rules, and there is no visual editing for people who don't want to see markup.

TypeWriter closes that gap:

- **Style guide compliance**: choose a style pack and variant (e.g. *Short essay* or *Thesis*), and layout, citations and word count follow the guide automatically, while a live checker flags violations of the guide's writing rules.
- **Native and offline**: a real desktop app, fast, with local files and no account.
- **Beautiful**: a modern Material 3 Expressive interface instead of a code-editor look.
- **Source and WYSIWYG side by side**: write in Typst, or click into the rendered pages and type and format there; the Typst source always stays the single source of truth.
- **Portable**: style packs are standard Typst template packages, so the same pack works in typst.app, VS Code/Tinymist and the Typst CLI, and can be shared as a file, through a git repository or via Typst Universe.

## Audience

### Primary users

1. **Students** (university and HBO) writing essays and theses that must follow a faculty style guide. Mostly non-technical, new to Typst, writing in Dutch and English. They use the app intensively in bursts around deadlines and need it to "just make it right".
2. **Academics and researchers** who write papers and longer works against journal or institute guides, are comfortable with markup, and want speed, the source editor and reliable citations.
3. **The project owner** as a daily power user: TypeWriter must be good enough to replace every other tool for their own Typst writing.

### Secondary users and stakeholders

- **Style pack authors** (students, teachers, course coordinators, community members) who turn a written style guide into a TypeWriter style pack with the in-app pack editor and share it.
- **Readers and graders** (teachers) who only receive the exported PDF; they never use TypeWriter, but the PDF must match the guide exactly.

## Scope

### In scope

- Open a folder as a multi-file Typst project, browse and manage its files, see the document outline, and reopen recent projects.
- Write in a source editor with Typst syntax highlighting, autocompletion, hover documentation, go-to-definition, formatting, inline errors and project-wide find & replace.
- See a live preview of the rendered document next to the source, with click-to-jump between preview and source.
- Edit directly in the preview (WYSIWYG): place the cursor, type, delete, select, and apply formatting (bold, italic, heading, list, quote, citation, figure) from a toolbar or shortcuts; every change is written into the Typst source.
- Start a new document from a style pack and variant through a wizard; TypeWriter ships one style pack, **TypeWriter Chicago**, with the variants **Short essay** and **Thesis**.
- Have layout and citation style applied automatically by the chosen style pack.
- Get live style-checker warnings for the pack's rules (word limit, block-quote length, quotation-mark style, passive voice, forbidden words such as *men*/*je*, superlatives, abbreviations defined on first use, figures referenced in the text, citations matching the bibliography), in Dutch and English, and dismiss individual warnings.
- Create and edit style packs (including variants) in a GUI pack editor, or edit their Typst and rules directly; packs are standard Typst template packages.
- Share style packs by exporting/importing a single file, installing from a git repository, or using Typst Universe.
- Browse, search, install, update and remove Typst Universe packages and templates in a plugin explorer.
- Manage references in a GUI (view, add, edit entries of the project's `.bib` or Hayagriva `.yml` file), insert citations with a citation picker in both the source editor and the preview, and fill entries by DOI or ISBN lookup.
- Spell-check Dutch and English offline, markup-aware, following the document's language settings.
- See a live word count and put it on the title page; choose what counts (headings counted by default; bibliography, front page and citations each switchable), with defaults from the style pack.
- Export to PDF, optionally PDF/A.
- Save manually, never lose work through a crash or dead battery (emergency backup every minute), and browse, compare and restore local snapshots (automatic every minute when changed, named, and before every PDF export; at most 3 MB per project).
- Optionally (off by default) use git and GitHub from inside the app: commit, diff, history, branches, push/pull, clone a repository, publish a project as a new GitHub repository, signing in with GitHub.
- Get warned when a style pack needs a font that is not installed, with an automatic metric-compatible fallback and a notice.
- Use the app in English or Dutch, with light, dark or system theme and a colour scheme derived from the system accent colour or a colour of choice, fully operable by keyboard and screen reader (WCAG 2.2 AA).
- Change the keyboard shortcut of every command, and move app settings, including shortcuts, to another computer as one file.
- Choose visual or source editing on first launch, with short, skippable tips.
- Receive updates automatically (macOS via the built-in updater, Linux via Flathub) and report crashes to GitHub with one click.

### Out of scope

- **Real-time collaboration** (shared live editing): large server and conflict-resolution effort; git covers asynchronous collaboration.
- **Accounts and cloud sync**: no backend; projects sync through git/GitHub or the user's own cloud folder.
- **Windows, iOS and Android**: macOS and Linux only.
- **AI assistant** of any kind: no LLM provider, keys or data sharing.
- **Grammar checking** beyond the style pack's pattern rules (no LanguageTool).
- **Zotero integration**: references come from `.bib`/`.yml` files and DOI/ISBN lookup.
- **Export formats other than PDF** (no DOCX, HTML, PNG or SVG export).
- **Editor extensions** (third-party code plugins extending TypeWriter itself); "plugins" means Typst Universe packages.
- **Importing LaTeX or Word documents.**
- **A hosted style-pack gallery or any other TypeWriter server.**
- **A CAOS- or Radboud-branded style pack**: the CAOS guide's rules are implemented in TypeWriter Chicago under a neutral name; nothing ships or is published under the CAOS or Radboud name.

### Constraints

- Free and open source under Apache-2.0; running costs €0 per month (no servers, no paid services, no Apple Developer Program: the macOS build is ad-hoc signed and not notarised).
- macOS 14 or later on Apple Silicon; Linux x86_64 through Flatpak.
- No telemetry or analytics of any kind.
- No hard deadline: the roadmap's Definition of Done decides when the project is finished, not the calendar.
- GitHub Actions minutes on the owner's account are exhausted until January 2027, so the main repository is public from day one (public repositories run CI for free).

## Success measures

| Measure | Target | By when |
|---|---|---|
| Owner's own Typst writing done in TypeWriter | 100% of the owner's Typst documents (no other editor used) | 6 months after 1.0 |
| Real documents handed in by students other than the owner, written in TypeWriter with a style pack | ≥ 10, counted in the "I handed it in" GitHub Discussions thread linked from the app | 6 months after 1.0 |
| Owner's own handed-in or published documents written in TypeWriter | ≥ 1 | 6 months after 1.0 |
