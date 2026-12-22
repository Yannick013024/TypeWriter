# Plan: foundation
Status: approved (2026-12-22)

Order: Feature 1 first. Features 2 and 3 can then run at the same time.

## Before starting (programmer, once)

Xcode 27.3 is installed but not active, and its first-launch setup is not done:

```sh
sudo xcode-select -s /Applications/Xcode.app/Contents/Developer
sudo xcodebuild -license accept
sudo xcodebuild -runFirstLaunch
```

## Worktree setup

Install: `just setup` (exists after task 1.2; needs `just`, `rustup`, Dart and Poppler. On the Mac: `brew install poppler`)
Configuration: none. Tests need no accounts, keys or secrets
Separate per worktree: `core/target`, `app/build` and `.dart_tool` are inside the worktree. Tests write settings and Typst packages only to temporary folders, never to the real app data or Typst folders. No ports, databases or containers
Check: `just ci`

## Feature 1: monorepo skeleton and bridge (P1.1)

Requirements: R-001, R-003
Depends on: none
Mode: sequential. It creates the shared configuration and dependencies that the other features use
Files: `app/`, `core/`, `justfile`, `.fvmrc`, `rust-toolchain.toml`, `.gitignore`, `LICENSE`, `README.md`, `.github/workflows/ci.yml`, `scripts/`, `spec/forbidden-names.txt`, `packs/typewriter-chicago/tests/` (test project only)

1.1 Forbidden names (R-003)
- Write the failing tests: the script finds a planted name in file contents, in a file name and in different case; it ignores `spec/`; it passes on a clean folder
- Implement: `scripts/check-names.sh`, reading `spec/forbidden-names.txt`
- Refactor and review

1.2 Toolchain and Rust workspace
- Write the failing tests: a test that all 13 crates exist with a README and that `tw-bridge/src/api/` has its 12 modules
- Implement: pinned tools, `just setup`, `just test`, the Cargo workspace, lint settings, licence, README stub
- Refactor and review

1.3 App directories
- Write the failing tests: macOS and Linux paths match tech-stack.md, including capitals. The `directories` crate's project path is lower case on Linux, so build the path from its base directory
- Implement: `tw-platform` directories, with a replaceable base folder for tests
- Refactor and review

1.4 Settings file
- Write the failing tests: defaults on first launch, round trip of every key, and every error case in requirements.md
- Implement: `tw-platform` settings with `toml_edit`
- Refactor and review

1.5 Flutter app and bridge. **Highest technical risk of this feature, so start with a build on both systems**
- Write the failing tests: widget test for the version and for the error message; integration test that the real app shows the version from Rust and creates `settings.toml` in a temporary folder
- Implement: Flutter app, bridge 2.13.0 with Native Assets, `just gen`, `just run`, `just e2e`. If Native Assets can't build on macOS or Ubuntu, switch to Cargokit and record it in requirements.md
- Refactor and review

1.6 Pack test project
- Write the failing test: the Typst CLI in use is version 0.15.1
- Implement: a small Rust test project that calls the Typst CLI, and `just pack-test`. Feature 3 only adds tests here and does not touch the `justfile`
- Refactor and review

1.7 CI (R-001)
- Write the failing check: a temporary pull request with a deliberately failing test must turn red. It is closed afterwards, never merged
- Implement: `just ci` and `ci.yml` on every pull request, with read-only permissions and actions pinned to a commit. Jobs: lint (formatting, clippy, analyzer, bindings up to date, names), tests on Ubuntu and macOS, app start on Ubuntu under Xvfb (X11) and Weston (Wayland) with a screenshot, app start on macOS, pack tests, and `tests-passed`, which is green only if all others are
- Refactor and review: also show that a pull request with only passing tests turns green

1.8 Required check on GitHub. **Ask the programmer for approval at that moment**
- Add `tests-passed` as a required check for `main` and `developer`. The existing `owner-only` ruleset exempts the owner, so use a ruleset without exemptions
- Check: GitHub refuses to merge the red pull request from 1.7

## Feature 2: branding (P1.2)

Requirements: none of its own; acceptance criteria of P1.2
Depends on: Feature 1
Mode: parallel
Files: `branding/`, icon files in `app/macos/` and `app/linux/`

2.1 Sketches
- Make at least three versions of the key with T in deep teal, at 512, 32 and 16 px on light and dark
- **Stop: the programmer chooses one**

2.2 Icon files
- Write the failing tests: every required size exists with the right dimensions; the `.icns` holds 16 to 1024 px; the SVG is valid and has no embedded fonts or external links
- Implement: `logo.svg`, a script that generates all sizes, `.icns`, hicolor icons, and the icons in the app
- Refactor and review

2.3 Colour
- Write the failing tests: in the light and dark schemes made from the seed colour, primary/on-primary and surface/on-surface reach 4.5:1
- Implement: `branding/README.md` with the hex code and both schemes
- Refactor and review

## Feature 3: TypeWriter Chicago package (P1.3)

Requirements: R-002, R-003
Depends on: Feature 1
Mode: parallel
Files: `packs/typewriter-chicago/`, `assets/fonts/`, `docs/chicago-conformance-checklist.md`

Tests compile example documents with the Typst CLI and the bundled fonts only, so results are the same on every computer. They read text and positions from the PDF with Poppler, and compare a few pages with approved images.

3.1 Checklist
- List every layout and citation rule of the reference guide as a yes/no item with an ID, in neutral words. No text is copied from the guide
- Review: the programmer checks the list against the guide

3.2 Package, variants and fonts (R-002)
- Write the failing tests: the manifest holds everything the roadmap lists; both variants compile as `@local/typewriter-chicago`; `typst init` works; wrong or missing fields give the described errors
- Implement: `typst.toml`, `lib.typ`, two starter documents, bundled TeX Gyre Termes and Liberation Serif with their licences
- Refactor and review

3.3 Page layout
- Write the failing tests: title page, font and 12 pt size, 20.7 pt line distance, margins, page numbers, headings, indents, no blank lines between paragraphs; for the thesis also contents, numbering and chapters on a new page
- Implement: layout for both variants
- Refactor and review

3.4 No indent at the top of a page
- Write the failing tests: the rule holds in a 30-page thesis example, without Typst's "did not converge" warning
- Implement: the page position workaround. If it stays unstable after a serious attempt, propose the roadmap change to the programmer and record the deviation in the checklist
- Refactor and review

3.5 Quotes
- Write the failing tests: single, nested double, block quote with indents on both sides and no marks, in Dutch and English
- Implement and review

3.6 Citation style. **Highest risk of the phase**
- Write the failing tests: one example per source type in the roadmap, in the text and in the bibliography, checked against the guide's format; "et al." from four authors; authors with the same surname; Dutch name particles; sorting; hanging indent; 3-em dash
- Implement: our own CSL file
- Refactor and review

3.7 *Ibid.* and a/b/c
- Write the failing tests: *ibid.* with and without page, after another work, next to another citation, and in a footnote; letters follow title order whatever the citation order; no letters without a clash; `.bib` and `.yml`
- Implement: template code that handles both
- Refactor and review

3.8 Illustrations
- Write the failing tests: separate numbering for tables, boxes and figures; captions above or below; source line under the illustration, in both languages
- Implement and review

3.9 Word count
- Write the failing tests: a document with a known count per category; the value from `sys.inputs.wordcount` wins
- Implement: the count inside the pack
- Refactor and review

3.10 Complete the checklist
- Link every item to a test or a manual check. An item Typst can't express is listed as a known deviation and shown to the programmer; it is never ticked silently
- Write the pack's README with how to use it in other Typst tools
