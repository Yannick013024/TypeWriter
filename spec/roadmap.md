# TypeWriter: Roadmap

> Part of the project constitution. See also [mission.md](mission.md) and [tech-stack.md](tech-stack.md).
> This is a living document: update a feature's status when it changes, and add a line to the changelog.
> Last updated: 2026-12-23

## How to read this roadmap

- **Phases run in order.** A phase starts when every feature in the previous phase is done.
- **Features within a phase run in parallel.** No feature depends on another feature in the same phase, and no two features in a phase need to restructure the same code, so they can be built at the same time by different people or agents.
- **Status** is one of: `todo`, `in progress`, `done`.
- Every feature is built test-first, ships its UI strings in English and Dutch, meets WCAG 2.2 AA for the UI it adds, and keeps CI green with the coverage gates from [tech-stack.md](tech-stack.md). These rules are part of every feature's acceptance and are not repeated per feature.
- Each area owns its crate in `core/crates/`, its bridge module `tw-bridge/src/api/<area>.rs` and its Flutter folder `app/lib/features/<area>/` (see *Parallel work rules* in tech-stack.md).

## Overview

| Phase | Goal | Features | Status |
|---|---|---|---|
| 1 | Foundation: the monorepo builds and runs an empty app on macOS and Linux; branding and the TypeWriter Chicago Typst package exist | 3 | done |
| 2 | Shared groundwork: CI, project/compile core, app shell and design system, logging | 4 | todo |
| 3 | Core editing: source editor, live preview, project panels, saving and recovery, PDF export, fonts, word count, packaging, custom shortcuts | 9 | todo |
| 4 | Writing tools and public beta: WYSIWYG, style checker, references, spell check, beta release | 5 | todo |
| 5 | Style packs and history: pack editor, pack sharing, plugin explorer, snapshots, citations in WYSIWYG, first-launch choice and tips | 6 | todo |
| 6 | Git, measurement and second beta: git/GitHub integration, performance suite, second beta release | 3 | todo |
| 7 | Validation and documentation: performance tuning, real-document validation, user docs | 3 | todo |
| 8 | Release 1.0: bug burn-down and release | 1 | todo |

---

## Phase 1: Foundation

**Goal:** A public monorepo with a Flutter + Rust skeleton that builds and runs on macOS and Linux; the brand assets exist; the TypeWriter Chicago style pack exists as a standalone Typst package that compiles with the Typst CLI.
**Depends on:** nothing

Requirements:

- R-001 (technical): The project MUST run the full test suite on every pull request into developer and main.
  Accepted when: a pull request with a failing test gets a red check, and one with only passing tests gets a green check. If GitHub has no macOS machine, the macOS tests may be skipped with a warning; they are then run on a Mac before merging.
- R-002 (W-003): The TypeWriter Chicago pack MUST compile without TypeWriter.
  Accepted when: Typst CLI 0.15.1 compiles both variants on a machine without TypeWriter.
- R-003 (technical): The repository MUST NOT contain CAOS or Radboud names outside `spec/`.
  Accepted when: a search outside `spec/` finds none.

### P1.1 Monorepo skeleton and Rust↔Dart bridge

- **Status:** done
- **Delivers:** The repository layout from tech-stack.md: Flutter 3.50.3 desktop app (`app/`, macOS 14 arm64 + Linux targets) and the Cargo workspace (`core/`) with empty crates, wired through flutter_rust_bridge 2.13 with one round-trip call; `tw-platform` resolving the app directories and reading/writing `settings.toml` (schema version 1 with every key from tech-stack.md, including log level and beta updates); FVM, `rust-toolchain.toml`, `justfile`, lint configs, Apache-2.0 `LICENSE`, `README.md` stub, `.gitignore`, a minimal GitHub Actions workflow that runs the full test suite on pull requests into `developer` and `main` (extended in P2.1), and the public GitHub repository with `main` and `developer` branches.
- **Acceptance criteria:**
  - [x] `github.com/Yannick013024/TypeWriter` exists, is public, has `main` and `developer` branches and contains `spec/`.
  - [x] On a fresh clone, `just setup && just run` opens an empty TypeWriter window on macOS 14+ (Apple Silicon) and on Ubuntu 24.04 (Wayland and X11).
  - [x] The window shows a version string obtained from a Rust function through the generated bridge.
  - [x] `just ci` runs locally and passes (fmt, clippy `-D warnings`, `dart format`, `flutter analyze` with very_good_analysis, unit tests, generated-bindings check).
  - [x] `settings.toml` is created in the platform app-data directory on first launch and round-trips every key (unit tests).
  - [x] All crates listed in tech-stack.md's repository layout exist in `core/crates/` with a README, and `tw-bridge/src/api/` has one module file per area.

### P1.2 Branding

- **Status:** done
- **Delivers:** TypeWriter's logo, app icon and brand seed colour in M3 Expressive style, in all formats needed by macOS and Linux.
- **Acceptance criteria:**
  - [x] `branding/` contains the logo (SVG), the macOS app icon (`.icns` with all sizes 16–1024 px) and Linux hicolor icons (SVG + PNG 16–512 px).
  - [x] `branding/README.md` documents the seed colour (hex) and shows light and dark M3 colour schemes generated from it, each meeting 4.5:1 text contrast for primary/on-primary and surface/on-surface.
  - [x] The icon is legible at 16 px and the owner approves the designs.

### P1.3 TypeWriter Chicago Typst package

- **Status:** done
- **Delivers:** `packs/typewriter-chicago`, a standard Typst template package implementing the reference style guide's layout and citation rules in two variants, **Short essay** and **Thesis**, with no CAOS or Radboud naming, plus the conformance checklist.
- **Acceptance criteria:**
  - [x] `typst.toml` is a valid Typst package manifest with a `[template]` entry and a `[tool.typewriter]` section listing both variants (id, EN/NL names, template, default word limit), the required font with fallbacks, and word-count defaults (headings on; bibliography, front page and citations off).
  - [x] `typst compile` with Typst CLI 0.15.1 succeeds for both variant templates, using the package as `@local/typewriter-chicago`.
  - [x] Short essay output: title page with title (bold, larger than body), optional subtitle, author, student number and word count; body 12 pt Times New Roman (fallback TeX Gyre Termes/Liberation Serif) with 1.5 line spacing; page numbers; bold body-size headings with a blank line before; italic sub-subheadings; first-line indents except for the first paragraph after a heading; no blank lines between paragraphs; left-aligned (justify optional); new sections continue on the same page; no table of contents and no heading numbers.
  - [x] Thesis output additionally has a table of contents after the title page, numbered chapters and sections, and each chapter starting on a new page.
  - [x] Quotations: inline quotes with single quotes and double quotes when nested; a block-quote function indents both sides, without quote marks.
  - [x] Citations and bibliography follow Chicago 17th author-date as the reference guide specifies (author year, page; multiple works separated by "; "; *ibid.*; 3-em dash for repeated authors; a/b suffixes for same author and year; hanging indent; alphabetical with single-author works before multi-author works), verified against the guide's examples for book, edited book, chapter, journal article (print and online with DOI), newspaper, review, thesis, conference paper and website.
  - [x] Tables and boxes are numbered separately from figures; table/box captions are above, figure captions below; a source line ("Bron:/Source:" or "Uit:/In:") is supported under the illustration.
  - [x] The template prints `sys.inputs.wordcount` when present and otherwise falls back to an in-Typst word count.
  - [x] `docs/chicago-conformance-checklist.md` lists every layout and citation rule of the reference guide as a yes/no item, and the package's tests (snapshot PDFs/PNGs of fixture documents) cover each item.

---

## Phase 2: Shared groundwork

**Goal:** CI runs on every pull request; the Rust core can open a project, hold its buffers, compile it and report diagnostics; the app has its shell, M3 Expressive theme and component library; logs and crash reports work.
**Depends on:** Phase 1

Requirements:

- R-004 (W-001): The program MUST offer a dark mode.
  Accepted when: choosing Dark changes every shell screen without a restart.
- R-005 (W-001): The program SHOULD follow the system theme by default.
  Accepted when: on a fresh install, switching the system to dark also switches the app.
- R-006 (W-002): The program MUST recompile within 100 ms after a one-character edit.
  Accepted when: the 30-page benchmark passes on the M1 reference machine.
- R-007 (W-005): The program MUST register every user command in one central list.
  Accepted when: a test fails if a menu item or toolbar button uses an unregistered command.
- R-008 (technical): The program MUST NOT write document text to logs.
  Accepted when: a marker string in a test document never appears in the logs.

### P2.1 CI pipeline

- **Status:** todo
- **Delivers:** The minimal test workflow from P1.1 extended into `.github/workflows/ci.yml`, running lint, core tests with coverage gate, app tests with coverage gate and goldens, end-to-end test harness on Linux (xvfb) and macOS, the benchmark job skeleton, build artifacts, `cargo deny`, and Dependabot.
- **Acceptance criteria:**
  - [ ] Every pull request runs the Linux jobs (`ubuntu-24.04`) of `lint`, `test-core`, `test-app`, `e2e-linux` and `build`. Pull requests into `developer` and `main` also run one macOS job, `macos`, with the core, app and `e2e` tests and the macOS build. `tests-passed` fails there if the macOS job did not succeed, except when GitHub had no machine for it: then it passes with a warning. All jobs pass on `developer`.
  - [ ] The macOS job runs on `macos-26`, because GitHub starts phasing out `macos-15` on 2 August 2027. The app still supports macOS 14.
  - [ ] A pull request with Rust line coverage below 80% or Flutter coverage below 70% fails CI (demonstrated with a test PR).
  - [ ] A pull request with out-of-date generated bindings, a clippy warning, a formatting error or a denied licence fails CI.
  - [ ] `lint` fails if a job in `ci.yml` is missing from the `needs` list of `tests-passed`, the only check that merging requires (demonstrated with a test PR).
  - [ ] An example integration test (app launches, window title visible) runs in `e2e-linux` and `macos`.
  - [ ] `build` uploads a macOS `.app` and a Flatpak bundle as workflow artifacts.
  - [ ] `.github/dependabot.yml` covers Cargo, pub and GitHub Actions weekly.

### P2.2 Project model and compile core

- **Status:** todo
- **Delivers:** The core's shared foundation: open a folder as a project; canonical buffers (`ropey`) with an edit-operation API and change broadcasting; file watching; atomic save; `typewriter.toml` read/write (format-preserving, schema version 1 with all sections from tech-stack.md: style, wordcount, checker, spelling, fonts); the shared diagnostic model; the Typst `World` (system + embedded + bundled fonts, Typst's standard package directories and downloading, `sys.inputs`); a debounced incremental compile service streaming diagnostics; style-pack metadata reading from `typst.toml` `[tool.typewriter]`; installation of the bundled pack into Typst's local package directory.
- **Acceptance criteria:**
  - [ ] Opening `fixtures/projects/short-essay` through the bridge returns its file tree and entrypoint, and compiling it returns a document with the expected page count and no errors.
  - [ ] An edit operation applied through the bridge is reflected in the buffer, broadcast to all subscribers and triggers a recompile; a syntax error yields a compiler diagnostic with the right file and range.
  - [ ] A file changed on disk by another program is reloaded (or flagged as a conflict if the buffer is dirty).
  - [ ] `typewriter.toml` round-trips without changing user formatting or comments; unknown keys are preserved.
  - [ ] Packages `@preview/...` are downloaded into and read from Typst's standard cache directory, and `@local/typewriter-chicago` resolves after first launch.
  - [ ] `sys.inputs` values passed by the caller are visible to the document.
  - [ ] Reading TypeWriter Chicago's manifest returns both variants with their EN/NL names, fonts and word-count defaults.
  - [ ] A test fails if the Typst libraries in `core/Cargo.lock` have another version than the Typst CLI that the pack tests use.
  - [ ] Recompile after a one-character edit on the 30-page benchmark fixture completes in ≤ 100 ms on the M1 reference machine (benchmark test).

### P2.3 App shell and design system

- **Status:** todo
- **Delivers:** The main window layout (navigation rail, source pane, preview pane, Problems panel, status bar, resizable split), the M3 Expressive theme from `material_ui` with the `tw_expressive` component package, dynamic colour (system accent on macOS and Linux, user seed choice, brand fallback), light/dark/system mode, macOS menu bar, a central list of commands with default shortcuts that every menu item and toolbar button uses, settings screen (theme, colour, language, debug logging) editing `settings.toml` through `tw-platform`, English/Dutch localisation scaffold, and the accessibility baseline.
- **Acceptance criteria:**
  - [ ] The shell shows the navigation rail entries Files, Outline, References, Packages, Snapshots and Git as placeholders, plus the source/preview split, Problems panel and status bar; pane sizes persist across restarts.
  - [ ] `tw_expressive` provides at least: button group, split button, expressive loading indicator, FAB menu and shape-morphing container, each with widget and golden tests and a demo in a debug-only gallery screen.
  - [ ] With "system colour" selected, changing the macOS accent colour, or the GNOME/KDE accent colour on Linux, changes the app's colour scheme without restart; a user-picked seed overrides it.
  - [ ] Light, dark and system modes work; all text in both themes has ≥ 4.5:1 contrast (automated contrast test on the theme).
  - [ ] Switching the UI language between English and Dutch in settings changes all shell strings immediately.
  - [ ] When a damaged `settings.toml` was set aside at launch, the app says that the settings were reset and gives the path of the old file, in English and Dutch.
  - [ ] On macOS, File/Edit/View/Window/Help menus appear in the global menu bar with standard shortcuts.
  - [ ] Every shell control is reachable and operable by keyboard and has a screen-reader label (verified with VoiceOver and Orca).

### P2.4 Logging and crash reporting

- **Status:** todo
- **Delivers:** Unified logging (Rust `tracing` + Dart `logging` through the bridge) to rotating files, panic/error capture, unclean-shutdown detection, and a crash dialog with "Report on GitHub".
- **Acceptance criteria:**
  - [ ] Logs are written to the platform log directories from tech-stack.md, rotate daily, keep 7 files of at most 5 MB, and contain no document text or tokens (test with a fixture containing a marker string).
  - [ ] A forced Rust panic in a bridge call is caught, logged and shown as an error; the app keeps running.
  - [ ] After killing the app process, the next launch shows the crash dialog; "Report on GitHub" opens a prefilled new-issue URL with version, OS and the last 200 log lines, which the user can review before submitting.
  - [ ] The log level follows the `log-level` key in `settings.toml` (`info` or `debug`), applied at startup and when the key changes.

---

## Phase 3: Core editing

**Goal:** A person can open or create a TypeWriter Chicago document, write it in the source editor with a live preview, never lose work, see the word count, set their own keyboard shortcuts, and export a correct PDF; release builds can be produced for both platforms.
**Depends on:** Phase 2

Requirements:

- R-009 (W-004): The source editor MUST suggest Typst functions while typing.
  Accepted when: typing `#tab` offers `table`.
- R-010 (W-002): The source editor MUST show typed characters within 16 ms.
  Accepted when: the performance test passes on the benchmark document.
- R-011 (W-002): The preview MUST update within 200 ms of a keystroke.
  Accepted when: the performance test passes on the benchmark document.
- R-012 (W-005): The program MUST let the user change the shortcut of every registered command.
  Accepted when: after a restart, a new shortcut for Export PDF works and the old one does not.
- R-013 (W-005): The program MUST warn when a chosen shortcut is already in use.
  Accepted when: the warning names the other command, and nothing changes until the user confirms.
- R-014 (W-005): The program MUST let the user restore default shortcuts.
  Accepted when: after a reset, every command has its default shortcut.
- R-015 (W-003): The program MUST transfer app settings between computers through one file.
  Accepted when: importing the file on a second computer gives the same theme, language and shortcuts.
- R-016 (technical): The settings file for transfer MUST NOT contain tokens or recent project paths.
  Accepted when: a test export with both present on the computer contains neither.
- R-017 (technical): The program MUST NOT lose more than 60 seconds of typing in a crash.
  Accepted when: after a forced stop, the restored text is at most 60 seconds old.

### P3.1 Source editor

- **Status:** todo
- **Delivers:** The source editor pane built on `re_editor`, bound to the core's buffers, with Typst highlighting, autocompletion, hover documentation, go-to-definition, `typstyle` formatting, inline diagnostics, multi-file tabs, and find & replace within a file and across the project.
- **Acceptance criteria:**
  - [ ] Typing in the editor sends edit operations to the core, and external buffer changes appear in the editor without losing the cursor position.
  - [ ] Syntax highlighting matches `typst-syntax`'s highlighting categories for markup, math and code (snapshot test on fixture files).
  - [ ] Completions appear for functions, parameters, labels, references and packages; hover shows documentation; go-to-definition jumps to the defining file and position (tests against fixtures).
  - [ ] "Format document" applies `typstyle` and is undoable.
  - [ ] Diagnostics from any source in the shared diagnostic model (compiler now; checker and spelling later) appear as underlines with messages on hover and in the Problems panel, grouped by source; clicking a problem jumps to it; quick fixes attached to a diagnostic are offered from a context menu and shortcut (tested with synthetic diagnostics).
  - [ ] Find & replace supports case sensitivity, whole word and regex, in-file and project-wide with a results list.
  - [ ] Typing echo is ≤ 16 ms on the benchmark fixture (performance test).

### P3.2 Live preview

- **Status:** todo
- **Delivers:** The preview pane rendering the compiled document as page tiles, with zoom, smooth scrolling, re-rendering only changed visible pages, click-to-jump from preview to source and cursor-follow from source to preview.
- **Acceptance criteria:**
  - [ ] The preview shows all pages of the fixture document sharply at device pixel ratio for zoom levels 50%–400% and "fit width".
  - [ ] After a keystroke, the updated preview appears within 200 ms on the 30-page benchmark fixture (performance test).
  - [ ] Clicking text in the preview moves the source editor's cursor to the corresponding source position; moving the source cursor scrolls the preview to and highlights the corresponding position.
  - [ ] Compile errors keep the last successful render visible with an error indicator.
  - [ ] Any diagnostic with a source range (from any source in the shared diagnostic model) is underlined at the matching place in the preview, and its quick fixes are offered from a context menu (tested with synthetic diagnostics).
  - [ ] The preview is reachable by keyboard and exposes page numbers to screen readers.

### P3.3 Project panels and new-document wizard

- **Status:** todo
- **Delivers:** The Files panel (create, rename, delete, move files and folders, add images), the Outline panel (document headings, click to navigate), recent projects on the start screen, "Open folder", and a "New document" wizard that creates a project from an installed style pack and variant.
- **Acceptance criteria:**
  - [ ] File operations in the Files panel are reflected on disk and in the core; deleting asks for confirmation.
  - [ ] The Outline panel lists the headings of the compiled document hierarchically and updates live; clicking a heading jumps there in source and preview.
  - [ ] The start screen lists recent projects (persisted in `settings.toml`) and offers "Open folder" and "New document".
  - [ ] The wizard lists installed style packs and their variants with EN/NL names; choosing TypeWriter Chicago → Short essay or Thesis creates a project folder with `main.typ`, a references file and `typewriter.toml` (pack, variant, word-count defaults), and opens it compiling without errors.
  - [ ] A "blank document" option creates a project without a style pack.

### P3.4 Saving and emergency backup

- **Status:** todo
- **Delivers:** Manual save (and save all), dirty-state indicators, unsaved-changes prompt on close, the emergency backup of dirty buffers every 60 s to app data, and recovery on next launch.
- **Acceptance criteria:**
  - [ ] Cmd/Ctrl+S writes the file atomically; dirty files show an indicator in tabs and the Files panel.
  - [ ] Closing the window or project with unsaved changes asks Save / Don't save / Cancel.
  - [ ] Within 60 s of an edit, the dirty buffer is present in `recovery/<project-hash>/` (integration test with a shortened interval).
  - [ ] After killing the process (simulating a dead battery) and relaunching, the user is offered to restore the unsaved changes; restoring brings back the text as of the last backup, at most 60 s old; declining discards the backup.
  - [ ] Backups are deleted after a clean save or close.

### P3.5 PDF export

- **Status:** todo
- **Delivers:** "Export PDF" with an option for PDF/A, using `typst-pdf` on the same compiled document as the preview (including any `sys.inputs` the core supplies), and an extension point that later features (snapshots) hook into before export.
- **Acceptance criteria:**
  - [ ] Exporting the short-essay fixture produces a PDF identical in content and layout to the preview.
  - [ ] With PDF/A enabled, the exported file validates as PDF/A-2b (veraPDF in the test suite).
  - [ ] The export dialog remembers the last folder per project and suggests `<title>.pdf`.
  - [ ] A pre-export hook API exists in the core and is covered by a test with a dummy hook.
  - [ ] Export errors (e.g. compile errors) are shown with a link to the first problem.

### P3.6 Font availability and fallback

- **Status:** todo
- **Delivers:** Bundled TeX Gyre Termes and Liberation Serif, detection of fonts a style pack requires but the system lacks, automatic use of the pack's fallback, and a visible notice.
- **Acceptance criteria:**
  - [ ] On a system without Times New Roman (CI Linux), opening a TypeWriter Chicago project shows a notice "Times New Roman is not installed; using TeX Gyre Termes (same metrics)" with a link explaining how to install the original font.
  - [ ] The document compiles with the fallback font, and the page count equals the page count with Times New Roman on macOS for the benchmark fixture.
  - [ ] When the required font is installed, no notice appears and the real font is used.
  - [ ] The notice is dismissible per project (stored in `typewriter.toml`).

### P3.7 Word count

- **Status:** todo
- **Delivers:** Live word counting in the core over the compiled document, with switchable categories (headings, bibliography, front page, citations), defaults from the style pack, per-document overrides in `typewriter.toml`, display in the status bar, and injection into the document as `sys.inputs.wordcount`.
- **Acceptance criteria:**
  - [ ] The status bar shows the live word count, updating ≤ 500 ms after typing stops.
  - [ ] A document-settings dialog lets the user switch each category; defaults come from the pack (headings on; bibliography, front page and citations off for TypeWriter Chicago) and overrides persist in `typewriter.toml`.
  - [ ] Counts match hand-counted expected values for fixture documents covering each category on and off (snapshot tests).
  - [ ] The title page of a TypeWriter Chicago document shows the same number as the status bar.
  - [ ] Dutch and English text are counted correctly, including hyphenated compounds and numbers (test cases).

### P3.8 Packaging and release pipeline

- **Status:** todo
- **Delivers:** The macOS DMG (ad-hoc signed, Sparkle 2 updater integrated via `auto_updater` with stable/beta channels), the Flatpak manifest building offline from source, the tag-triggered release workflow publishing GitHub Releases and the appcast, and a beta-updates toggle in settings.
- **Acceptance criteria:**
  - [ ] `just dmg` produces `TypeWriter-<version>-arm64.dmg`; after "Open Anyway", it launches on a clean macOS 14 machine.
  - [ ] `just flatpak` builds and installs `io.github.Yannick013024.TypeWriter` offline from source with the permissions listed in tech-stack.md, and it launches on Ubuntu 24.04 and Fedora (current release).
  - [ ] Pushing a test tag on a fork runs `release.yml`, creates a GitHub (pre-)release with the DMG and Flatpak bundle, and updates `appcast.xml` on the `appcast` branch with an EdDSA-signed item in the correct channel.
  - [ ] An installed older build detects and installs a newer test release through Sparkle; with "beta updates" off, beta items are ignored.
  - [ ] The Flathub submission manifest passes `flatpak-builder-lint`.

### P3.9 Keyboard shortcuts and settings transfer

- **Status:** todo
- **Delivers:** A settings screen to change the shortcut of every command in the central command list (P2.3), with conflict warnings and reset to defaults, stored in `settings.toml`; export and import of the app settings, including shortcuts, as one file.
- **Acceptance criteria:**
  - [ ] R-012, R-013 and R-014 (changing, conflict warning, reset) pass on macOS and Linux.
  - [ ] R-015 and R-016 (settings transfer without tokens or recent project paths) pass.

---

## Phase 4: Writing tools and public beta

**Goal:** The preview is editable, style packs are checked live, references and spelling are managed in the app, and a public beta is out.
**Depends on:** Phase 3

Requirements:

- R-018 (W-006): The program MUST let the user type directly in the preview.
  Accepted when: text typed in the preview appears in the source.
- R-019 (W-006): The program MUST let the user format text in the preview without writing markup.
  Accepted when: bold, heading, list and block quote each work from the toolbar with the source pane hidden.
- R-020 (W-002): The preview MUST show typed characters within 16 ms.
  Accepted when: the performance test passes on the benchmark document.
- R-021 (technical): A preview edit MUST NOT change source text outside the edited range.
  Accepted when: source comparisons before and after each edit type show only the intended change.
- R-022 (technical): The program MUST NOT send a DOI or ISBN lookup without a user action.
  Accepted when: a test records no lookup requests until the user starts one.

### P4.1 WYSIWYG editing in the preview

- **Status:** todo
- **Delivers:** A caret, typing, deleting, selection, clipboard and undo in the preview, mapped to source edits; a shared formatting toolbar and shortcuts (bold, italic, heading levels, bullet/numbered list, block quote, figure) working in both the preview and the source editor; read-only handling for code-generated content.
- **Acceptance criteria:**
  - [ ] Clicking in body text in the preview places a caret; typing, Backspace/Delete, Enter (new paragraph), arrow-key navigation and Shift-selection produce the corresponding source edits, and the source editor shows them live.
  - [ ] Bold, italic, heading 1–3, lists, block quote and "insert figure" (image + caption) apply to the selection in either pane and generate idiomatic Typst markup (snapshot tests of resulting source).
  - [ ] Copy/cut/paste of plain text and undo/redo work in the preview and share one undo history with the source editor.
  - [ ] Content without a direct source span (e.g. produced inside `#for` loops or by template functions) shows a "read-only: generated content" hint instead of accepting input.
  - [ ] Typing echo in the preview is ≤ 16 ms (shown optimistically before recompile) and the preview converges with the compiled result within 200 ms on the benchmark fixture.
  - [ ] Preview editing is fully keyboard-operable and announces caret position and formatting to VoiceOver/Orca.

### P4.2 Style checker

- **Status:** todo
- **Delivers:** The rule engine in `tw-check` implementing all schema-1 rule types from tech-stack.md, configured from `[tool.typewriter]`; findings in the editors and Problems panel with EN/NL messages and explanations; dismissal per occurrence stored in `typewriter.toml`; TypeWriter Chicago's rule set added to its manifest.
- **Acceptance criteria:**
  - [ ] Each rule type (`word-limit`, `word-list`, `pattern`, `passive-voice`, `quote-style`, `block-quote-length`, `abbreviation-first-use`, `figure-referenced`, `citation-bibliography-match`, `heading-reference-start`) has positive and negative test cases in Dutch and English, and the language of each span follows `text.lang`.
  - [ ] TypeWriter Chicago's manifest contains rules covering every writing rule of the reference guide that is mechanically checkable (listed in `docs/chicago-conformance-checklist.md` with the rule id that covers it).
  - [ ] On a fixture essay seeded with one violation of each rule, every violation is reported once with the correct range, and a clean fixture essay produces zero findings.
  - [ ] Findings appear ≤ 500 ms after typing stops on the benchmark fixture.
  - [ ] Dismissing a finding hides it, persists across restarts via `typewriter.toml`, and survives unrelated edits elsewhere in the document; a "show dismissed" toggle reveals them.
  - [ ] Each finding is a `checker` diagnostic with the rule's explanation and, where defined, a quick fix (e.g. convert to block quote, swap quote marks).

### P4.3 References: manager, picker and lookup

- **Status:** todo
- **Delivers:** The References panel to view, search, add, edit and delete entries in the project's `.bib` or `.yml` file through forms; a reusable citation picker component inserting citations with optional page numbers into the source editor (opened by shortcut and from the References panel; toolbar buttons come in P5.5); DOI lookup (Crossref, fallback DataCite) and ISBN lookup (Open Library) filling the form.
- **Acceptance criteria:**
  - [ ] The panel lists entries from both `.bib` and `.yml` fixtures; forms exist for the entry types in the reference guide (book, edited/translated book, chapter, journal article, newspaper/magazine article, review, thesis, conference paper, website, video).
  - [ ] Edits are written back preserving entries the form didn't touch (round-trip tests for both formats).
  - [ ] The citation picker (keyboard shortcut in the source editor, or "Insert citation" in the References panel) searches by author, title or year and inserts `@key` or `#cite(<key>, supplement: [p. 113–114])` at the cursor.
  - [ ] Entering a DOI fills title, authors, year, journal, volume, pages and DOI from Crossref (mocked HTTP in tests; one live smoke test); DataCite is used when Crossref has no record; ISBN fills a book entry from Open Library.
  - [ ] Offline or not-found lookups show a clear message and leave the form editable.

### P4.4 Spell checking (Dutch and English)

- **Status:** todo
- **Delivers:** Offline, markup-aware spell checking with bundled OpenTaal Dutch and LibreOffice English dictionaries via `spellbook`, following `text.lang` per span, with suggestions, "add to project dictionary" (stored in `typewriter.toml`) and ignore.
- **Acceptance criteria:**
  - [ ] Misspelled words in markup text are underlined in the source editor and the preview; code, labels, references, URLs and math are never flagged (fixture tests).
  - [ ] A Dutch paragraph with an English quotation (`#text(lang: "en")[…]`) is checked with the right dictionary per span.
  - [ ] Each misspelling is a `spelling` diagnostic carrying up to 5 suggestions as quick fixes, so the existing context menu in both panes offers them; choosing one applies an edit.
  - [ ] "Add to project dictionary" persists the word in `typewriter.toml` and clears all its occurrences; "ignore" clears one occurrence.
  - [ ] Spell results appear ≤ 500 ms after typing stops on the benchmark fixture.

### P4.5 Public beta release

- **Status:** todo
- **Delivers:** The first public beta (`v0.5.0-beta.1`), aimed at source-editor users, built from `developer` as it stood when Phase 3 was completed (editing, live preview, TypeWriter Chicago, PDF export), on GitHub Releases (DMG, Sparkle beta channel) and the Flathub beta channel, with install instructions and the feedback channels live.
- **Acceptance criteria:**
  - [ ] Tag `v0.5.0-beta.1` on `main` (merged from `developer` with the owner's consent) produces a GitHub pre-release with the DMG and Flatpak bundle.
  - [ ] The app is submitted to Flathub and available on its beta branch.
  - [ ] `README.md` explains installation on macOS (including "Open Anyway" with screenshots) and Linux (Flathub beta).
  - [ ] The GitHub Discussions thread "I handed it in" exists and the app's Help menu links to it and to "Report a bug".
  - [ ] The owner has installed the beta from the public artifacts on both platforms and written at least one document in it.

---

## Phase 5: Style packs and history

**Goal:** Users can create, edit and share style packs, browse Typst Universe, use local snapshots, insert citations in the preview, and get started through a first-launch choice and tips.
**Depends on:** Phase 4

Requirements:

- R-023 (W-007): The program MUST ask on first launch whether the user prefers visual or source editing.
  Accepted when: the choice appears on a fresh install and not on the second launch.
- R-024 (W-006): Visual editing MUST hide the source pane.
  Accepted when: after choosing it, a new document opens with only the preview.
- R-025 (W-007): The program MUST let the user change the editing mode later.
  Accepted when: switching it from the View menu works without a restart.
- R-026 (W-007): The program MUST show at most 5 tips after the first-launch choice.
  Accepted when: a fresh install shows between 1 and 5 tips.
- R-027 (W-007): The program MUST let the user skip all tips at once.
  Accepted when: one action closes them and they stay away after a restart.
- R-028 (W-007): The program SHOULD let the user reopen the tips.
  Accepted when: the Help menu starts them again.
- R-029 (W-003): The program MUST transfer a style pack through one file without changing it.
  Accepted when: the exported and imported packs are identical byte for byte.
- R-030 (technical): Snapshots MUST NOT create or change a `.git` folder in the project.
  Accepted when: the project's `.git` state is identical before and after a snapshot.

### P5.1 Style pack editor

- **Status:** todo
- **Delivers:** A GUI to create a new style pack (from scratch or by duplicating an installed one) and edit its settings: variants, page/font/spacing/heading/title-page parameters exposed by the template, required fonts and fallbacks, word-count defaults, word limits and checker rules; with direct access to the pack's Typst files and manifest for power users.
- **Acceptance criteria:**
  - [ ] Duplicating TypeWriter Chicago creates a new local package with a new name that compiles and appears in the new-document wizard.
  - [ ] Changing a parameter (e.g. line spacing, word limit) in the form updates `typst.toml` and the template defaults; a live sample document preview reflects the change.
  - [ ] Variants can be added, renamed (EN/NL) and removed.
  - [ ] Checker rules can be added, edited and removed for every rule type, with validation errors shown inline.
  - [ ] The resulting package is a valid Typst package: `typst init @local/<name>` and `typst compile` succeed with Typst CLI 0.15.1, and other tools ignore `[tool.typewriter]` without errors.

### P5.2 Style pack sharing

- **Status:** todo
- **Delivers:** Export of a style pack to a single `.twpack` file, import of `.twpack` files (also by double-click/file association), and installing a pack from a git repository URL.
- **Acceptance criteria:**
  - [ ] Export then import on another machine yields an identical package (byte-for-byte file comparison test).
  - [ ] Opening a `.twpack` file from Finder/Files launches TypeWriter's import dialog (macOS document type and Linux MIME type registered).
  - [ ] Installing from a public git URL clones the package into Typst's local package directory and validates its manifest; invalid packages are rejected with a reason.
  - [ ] Importing a pack whose name and version already exist asks to replace or keep both.

### P5.3 Plugin explorer (Typst Universe)

- **Status:** todo
- **Delivers:** (in the `universe` module of `tw-packs`; the pack editor and pack sharing features own the `editor` and `share` modules) The Packages panel to browse, search and filter Typst Universe packages and templates, view details (description, version, README), install, update and remove them, list local packages, and start a new document from a Universe template.
- **Acceptance criteria:**
  - [ ] The explorer loads `packages.typst.org/preview/index.json` (cached 24 h) and supports search by name, keyword and category, and a filter for templates.
  - [ ] Install puts the package in Typst's standard cache directory, where the Typst CLI also finds it; remove deletes it; "update available" appears when a newer version exists.
  - [ ] A Universe template can be used in the new-document wizard.
  - [ ] Offline, the explorer shows installed packages and a clear offline message.
  - [ ] Tests run against a local fixture index; one live smoke test hits the real index.

### P5.4 Local snapshots

- **Status:** todo
- **Delivers:** Automatic snapshots every minute when the project changed, named snapshots, a pre-export snapshot through the P3.5 hook, the Snapshots panel with timeline, diff view (reusable diff component) and restore (whole project or single file), the 3 MB per-project cap with oldest-first thinning, and a storage meter.
- **Acceptance criteria:**
  - [ ] Editing for 3 minutes produces 3 automatic snapshots; idle minutes produce none (integration test with an accelerated clock).
  - [ ] "Create named snapshot" and every PDF export add a snapshot of the corresponding kind.
  - [ ] The diff view shows line-level changes between any snapshot and the current state or another snapshot; restore of one file or the whole project works and is itself undoable through a new snapshot.
  - [ ] With a fixture history exceeding 3 MB, the oldest automatic snapshots are removed first until the store is ≤ 3 MB; named and pre-export snapshots are removed only after a warning dialog; a project whose current state alone exceeds 3 MB snapshots only text files and shows a notice.
  - [ ] Snapshots are stored in app data and never create or modify a `.git` folder in the project.
  - [ ] Settings show snapshot storage used per project.

### P5.5 Citations in the WYSIWYG preview

- **Status:** todo
- **Delivers:** A citation button on the shared formatting toolbar (P4.1) opening the citation picker (P4.3) in both panes, and the picker's shortcut while editing in the preview.
- **Acceptance criteria:**
  - [ ] The toolbar's citation button inserts at the cursor in the source editor.
  - [ ] In the preview, the toolbar's citation button and shortcut open the picker and insert the citation at the caret, and the rendered citation appears in Chicago author-date form within 200 ms.
  - [ ] Editing the page supplement of an existing citation from the preview updates the source.
  - [ ] The flow is keyboard-operable and announced by screen readers.

### P5.6 First-launch choice and tips

- **Status:** todo
- **Delivers:** A first-launch choice between visual editing (source pane hidden) and source editing, stored in `settings.toml` and changeable from the View menu, followed by at most 5 short, skippable tips that can be reopened from the Help menu.
- **Acceptance criteria:**
  - [ ] R-023, R-024 and R-025 (first-launch choice, hidden source pane, changing the mode later) pass.
  - [ ] R-026, R-027 and R-028 (number of tips, skipping, reopening) pass.

---

## Phase 6: Git, measurement and second beta

**Goal:** Optional git/GitHub integration works, the performance suite measures every budget, and a second public beta with visual editing is out.
**Depends on:** Phase 5

Requirements:

- R-031 (W-002): The project MUST measure every performance budget with one command.
  Accepted when: `just bench` shows pass or fail for each budget.
- R-032 (W-006): The second beta MUST support a complete document without the source editor.
  Accepted when: using the public download, a document is created, written and exported with the source pane hidden.
- R-033 (technical): The program MUST NOT store the GitHub token outside the system keychain.
  Accepted when: after sign-in, a search of app files and logs does not find the token.

### P6.1 Git and GitHub integration

- **Status:** todo
- **Delivers:** An opt-in Git panel (off by default, auto-offered when a project is a git repository) with status, stage, commit, diff (reusing P5.4's diff component), history, branches (create/switch), push/pull/sync with conflict notice, clone a repository as a project, publish a project as a new GitHub repository, and "Sign in with GitHub" via the device flow with the token in the OS keychain.
- **Acceptance criteria:**
  - [ ] With git disabled in settings, no git UI is visible except an offer when opening a git repository.
  - [ ] Commit, diff, history, branch create/switch, push and pull work against a local bare test remote (integration tests) and against GitHub (manual test on a throwaway repository).
  - [ ] Pull with conflicting changes stops with a clear notice listing conflicted files; no data is lost.
  - [ ] "Sign in with GitHub" shows the device code, completes the device flow, stores the token in the Keychain/Secret Service, and "Sign out" removes it; the token never appears in logs or files (test).
  - [ ] Clone from a GitHub URL opens the project; "Publish to GitHub" creates a new (public or private) repository and pushes.
  - [ ] Non-GitHub HTTPS remotes prompt for credentials and SSH remotes use ssh-agent.

### P6.2 Performance measurement suite

- **Status:** todo
- **Delivers:** Automated measurement of every performance budget (typing echo, keystroke→preview, checker latency, cold start, memory) on the benchmark fixture, in CI and runnable on the reference machines with one command, with a report.
- **Acceptance criteria:**
  - [ ] `just bench` runs all budget measurements and prints a pass/fail table against the budgets in tech-stack.md.
  - [ ] The CI `bench` job runs the suite on Linux and macOS runners and stores the report as an artifact.
  - [ ] Results on the M1 MacBook Air and the mid-range Linux laptop are recorded in `docs/performance.md`.

### P6.3 Second public beta

- **Status:** todo
- **Delivers:** The second public beta (`v0.6.0-beta.1`), built from `developer` as it stood when Phase 5 was completed (including visual editing, the first-launch choice and tips), aimed at users who prefer visual editing, on the same channels as P4.5.
- **Acceptance criteria:**
  - [ ] Tag `v0.6.0-beta.1` on `main` (merged from `developer` with the owner's consent) produces a GitHub pre-release with the DMG and Flatpak bundle, and the Flathub beta branch is updated.
  - [ ] R-032 (a complete document without the source editor) passes on the public artifacts on both platforms.

---

## Phase 7: Validation and documentation

**Goal:** TypeWriter meets the performance and real-document quality bars, and its documentation is complete.
**Depends on:** Phase 6

Requirements:

- R-034 (W-002): The program MUST start to an editable document within 2 seconds.
  Accepted when: the cold start test passes on both reference machines.
- R-035 (W-007): A non-technical first-time user SHOULD be able to export a short essay within 15 minutes without help.
  Accepted when: at least 2 of 3 test users succeed.
- R-036 (technical): The program MUST NOT use more than 600 MB of memory on the benchmark document.
  Accepted when: the memory test passes on both reference machines.

### P7.1 Performance tuning

- **Status:** todo
- **Delivers:** Optimisations until every performance budget passes on both reference machines.
- **Acceptance criteria:**
  - [ ] `just bench` passes every budget on the M1 MacBook Air and on the mid-range Linux laptop; results are updated in `docs/performance.md`.

### P7.2 Real-document validation

- **Status:** todo
- **Delivers:** The owner writes a complete Short essay and a complete Thesis in TypeWriter with TypeWriter Chicago, and both exported PDFs are checked against the conformance checklist.
- **Acceptance criteria:**
  - [ ] Both documents are real (not fixtures), written entirely in TypeWriter, using source and WYSIWYG editing, references, citations and the checker.
  - [ ] Both exported PDFs pass every item of `docs/chicago-conformance-checklist.md` (recorded item by item in `docs/validation-report.md`).
  - [ ] Every defect found is filed as a GitHub issue with a severity label.

### P7.3 User documentation

- **Status:** todo
- **Delivers:** `README.md` and `docs/` covering installation on macOS (with "Open Anyway") and Linux, a user guide for every feature, and "Write your own style pack" (structure, `[tool.typewriter]` schema, rule types, variants, sharing, publishing to Typst Universe), in English with a Dutch user guide.
- **Acceptance criteria:**
  - [ ] Every in-scope capability in mission.md has a section in the user guide.
  - [ ] The style pack guide documents every `[tool.typewriter]` key and rule type with an example, and a reader who follows it creates a working pack (verified by someone who did not build TypeWriter).
  - [ ] `docs/nl/` contains the Dutch user guide.
  - [ ] The app's Help menu opens the documentation on GitHub.

---

## Phase 8: Release 1.0

**Goal:** TypeWriter 1.0 is publicly available on macOS and Linux.
**Depends on:** Phase 7

Requirements:

- R-037 (technical): Version 1.0 MUST NOT be released with open critical or high issues.
  Accepted when: GitHub shows zero open issues with those labels at release.
- R-038 (W-002): Version 1.0 MUST meet every performance budget.
  Accepted when: `just bench` passes on the release commit.

### P8.1 Release readiness and version 1.0

- **Status:** todo
- **Delivers:** Triage of all open GitHub issues (from the beta and validation), fixes for every critical and high bug, then `v1.0.0` tagged on `main` and published through the release pipeline to GitHub Releases, the Sparkle stable channel and Flathub stable.
- **Acceptance criteria:**
  - [ ] Every open issue carries a severity label (critical/high/medium/low), and zero open issues are labelled critical or high.
  - [ ] `just bench` and the full CI still pass on `developer` after the fixes.
  - [ ] `developer` is merged into `main` with the owner's explicit consent and tagged `v1.0.0`.
  - [ ] The GitHub Release `v1.0.0` contains the DMG and Flatpak bundle; the stable appcast item is live; Flathub stable shows 1.0.0.
  - [ ] A beta install updates itself to 1.0.0 via Sparkle (macOS) and Flathub (Linux).

---

## Definition of Done

The project is done when every box below is checked. Each item can be verified by someone who was not involved in planning.

- [ ] Every feature in every phase above has status `done`.
- [ ] TypeWriter `v1.0.0` is published on GitHub Releases (macOS DMG with Sparkle stable channel) and on Flathub stable, and installs and launches on a clean macOS 14 (Apple Silicon) machine and a clean Ubuntu 24.04 machine.
- [ ] The owner has written a real Short essay and a real Thesis in TypeWriter, and both exported PDFs pass every item of `docs/chicago-conformance-checklist.md` (`docs/validation-report.md`).
- [ ] Zero open GitHub issues labelled critical or high; all CI checks green on `main`; Rust line coverage ≥ 80% and Flutter line coverage ≥ 70%.
- [ ] `just bench` passes every performance budget on the M1 MacBook Air and the mid-range Linux laptop (`docs/performance.md`).
- [ ] `README.md` covers installation (including macOS "Open Anyway"), and `docs/` contains the user guide (English and Dutch) and the "Write your own style pack" guide.
- [ ] The repository contains no CAOS- or Radboud-named pack, text or asset.
- [ ] The owner signs off that the project is done (recorded in the changelog below).

**After done:** TypeWriter enters maintenance mode: follow new Typst releases, fix bugs reported in GitHub Issues, and track the success measures in mission.md for six months after 1.0 (owner's daily use; ≥ 10 student hand-ins in the "I handed it in" thread). New wishes go through the user-wishes process into a version 2 roadmap.

## Changelog

| Date | Change |
|---|---|
| 2026-12-22 | Roadmap created from the constitution interview. |
| 2026-12-22 | Removed the accessibility audit feature (formerly P7.1) and its Definition of Done item at the owner's request; Phase 7 features renumbered. Per-feature WCAG 2.2 AA acceptance remains. |
| 2026-12-22 | Processed user wishes W-001 to W-007: added requirements R-001 to R-038 and features P3.9 (shortcuts and settings transfer), P5.6 (first-launch choice and tips) and P6.3 (second public beta); P1.1, P2.1, P2.3 and P4.5 adjusted to match. |
| 2026-12-23 | After the review of Phase 1, added acceptance criteria to P2.1 (`tests-passed` covers every job), P2.2 (one Typst version for app and pack tests) and P2.3 (message about a damaged settings file). |
| 2026-12-23 | Phase 1 done. P1.3: dropped the rule against an indent at the top of a page, which was unstable in Typst. P2.1: macOS jobs run only on pull requests into `developer` and `main`. The benchmark document has sources and citations. |
| 2026-12-23 | R-001 and P2.1: one macOS job instead of two, on `macos-26` from Phase 2. It may be skipped with a warning when GitHub has no machine, because that blocked merging for hours. |
