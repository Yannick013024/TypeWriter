# Validation: foundation

A test is a small program that uses a part of TypeWriter and compares the result with what we expect. Green means it matched. Red means something is broken or changed.

## How to run the tests

Run these in the project folder. The first run takes longer because everything must be downloaded and built.

| Command | What it does | Good result |
|---|---|---|
| `just setup` | Installs the tools the project needs | Ends without the word `error` |
| `just ci` | Runs every check that this computer can run | Ends without an error; no test is listed as `FAIL` or `failed` |
| `just pack-test` | Tests only the style pack | All tests listed as `PASS` |

The Linux checks run on GitHub. Open the pull request and look at the checks at the bottom: `tests-passed` must have a green tick.

## Tests

Types: **unit** tests one rule, **integration** tests parts working together, **e2e** starts the real app.

| Requirement | Type | What the test does | If this breaks, the user sees |
|-------------|------|--------------------|-------------------------------|
| R-001 | e2e | Opens a pull request with a test that fails on purpose, then one with only passing tests | Broken versions can be merged without anyone noticing |
| R-002 | integration | Compiles both variants with only the Typst CLI | The style pack doesn't work in typst.app or VS Code |
| R-003 | integration | Searches all files outside `spec/` for the forbidden names | An institution's name in a public product, without permission |
| P1.1 | e2e | Starts the app on macOS, X11 and Wayland and reads the version from Rust | The app doesn't open, or shows an error |
| P1.1 | unit | Shows an error text when the bridge fails | An empty window without explanation |
| P1.1 | unit | Writes and reads every setting | Settings are forgotten after a restart |
| P1.1 | unit | Opens damaged, newer and read-only settings files | The app doesn't start, or the user's settings are lost |
| P1.1 | unit | Checks the app data folder on both systems | Settings end up in the wrong place and seem to disappear |
| P1.1 | integration | Checks that all crates and bridge modules exist | Nothing; it protects the structure for later phases |
| P1.1 | integration | Checks that the generated bridge code is up to date | The app crashes when it calls Rust |
| P1.2 | unit | Checks all icon sizes | A blurry or missing icon in the Dock or app menu |
| P1.2 | unit | Calculates the contrast of the brand colours | Text that is hard to read |
| P1.3 | integration | Checks the manifest and the error messages | A variant is missing, or a mistake gives an unclear error |
| P1.3 | integration | Measures font, line distance, margins, headings and indents in the PDF | The PDF doesn't follow the style guide |
| P1.3 | integration | Checks contents, numbering and new pages in the thesis | A thesis that looks like a short essay |
| P1.3 | integration | Checks single, nested and block quotes | Wrong quotation marks |
| P1.3 | integration | Compares citations and bibliography for every source type | Wrong references, which cost marks |
| P1.3 | integration | Checks *ibid.*, the 3-em dash and a/b letters | References that point to the wrong work |
| P1.3 | integration | Checks caption positions, numbering and source lines | Captions in the wrong place or wrong numbers |
| P1.3 | integration | Counts the words of a document with a known count | A wrong word count on the title page |

The citation tests matter most: that code is new, and a mistake is hard to spot by eye.

## Check it yourself

1. Get a fresh copy of the project in a new folder and run `just setup && just run`. You should see a window titled TypeWriter with a version number.
2. Look at the icon in the Dock. You should recognise the key with the T.
3. Close the app. In Finder choose Go → Go to Folder and enter `~/Library/Application Support/io.github.Yannick013024.TypeWriter`. You should see `settings.toml`.
4. Open the pull request on GitHub, go to the test run and view the two Linux screenshots. You should see the same window.
5. Open `branding/` and view the 16 px icon. You should still be able to read the T.
6. Follow [Write your first essay](../../packs/typewriter-chicago/README.md#write-your-first-essay) to make a short essay and a thesis with the Typst CLI. Open both PDFs next to the reference guide and go through `docs/chicago-conformance-checklist.md`.
7. Check in those PDFs that the font is Times New Roman (Preview: Tools → Show Inspector, or compare it with a Word document).
8. Check five references in the PDF against the examples in the guide.

## Security

- [x] Permissions: the app has no users or server. The CI workflow can only read the repository
- [x] GitHub rules only became stricter, and the programmer approved the change
- [x] Input from users and external systems is validated: `settings.toml` and the pack's fields
- [x] No secrets in code, logs or git
- [x] Personal data: example documents use made-up names and student numbers
- [x] The reference guide itself is not in the repository
- [x] Fonts and other files from outside have their licence next to them

## Ready to merge when

- [x] Every MUST and MUST NOT has a passing test
- [x] Every SHOULD and SHOULD NOT is met, or the deviation is explained
- [x] The full test suite passes
- [ ] The automated test run on the pull request is green. **Not met on the last commit:** GitHub had no machine for `test (macos-15)`. The programmer approved merging without it; see *Changes during replanning*
- [x] The review has no blocking findings
- [x] The programmer chose the logo and approved the brand colour
- [x] Every checklist item is linked to a check or listed as a known deviation
- [x] The programmer did the manual checks

## Results

Filled in by yannick-implementation on 2026-12-22.

### Test output

Run on the spec branch on macOS after the last merge, the cleanup of the pack tests. All parts of `just ci` passed:

| Part | Result |
|---|---|
| Lint, formatting, bindings and forbidden names | No problems |
| Name check script | All 9 tests passed |
| Rust core | 24 of 24 passed |
| Flutter app | 15 of 15 passed |
| Style pack | 188 of 188 passed |
| Real app on macOS (e2e) | 1 of 1 passed |

GitHub Actions:

- Features 1 and 2: every check was green, on Linux and macOS.
- Feature 3 (`217c017`): every Linux check was green, including the app start on X11 and Wayland. **The two macOS jobs had not finished.** GitHub had no machines for hours, so the programmer approved merging into the spec branch without them. The feature changes only the pack, its fonts and the checklist. The pull request to `developer` can't be merged without these jobs.
- R-001: pull request 2, with a test that fails on purpose, was blocked. It is closed and was never merged.

### Reviews

Each feature was reviewed by an independent agent that did not write the code. Every blocking finding was reproduced before it was fixed.

| Feature | Round | Blocking findings | What happened |
|---|---|---|---|
| 1 Skeleton, bridge and CI | 1 | Saving deleted the comment above a changed setting | Fixed test-first, with file permissions, a name check that passed when git failed, and a leftover temporary file |
| 1 | re-reviews | None | Merged |
| 2 Branding | all | None left | The check of the window icon on X11 could never pass, because `xprop` stops at 500,000 bytes. Fixed, and shown red without the icon (pull request 4) and green with it. Merged |
| 3 TypeWriter Chicago | 1 | Seven: letters missing from the fourth author on; lost source of a quotation; *ibid.* pointing to the wrong work (two ways); broken 3-em dash for editors; edited volume set as an article; article without a volume; wrong order of letters | All fixed test-first |
| 3 | 2 | One: names such as "De Boeck" and "van 't Hof" sorted in the wrong place | Fixed at the cause: the pack now reads names and years by the same rules as Typst, and `entries.rs` compares both for about 250 entries |
| 3 | 3 | Two: a source without an author lost its name in the sentence; articles printed their publisher | The work stopped after three rounds. The programmer approved one more round; both fixed |
| 3 | 4 | None | Three small findings, listed below |

Not fixed, because it is small or rare:

- Feature 2: the tests compare the picture inside `TypeWriter.icns` at three of its seven sizes. The app itself uses separate PNG files, and those are all checked.
- Feature 2: the message of commit `be9d766` names the wrong cause; `ae06dbd` has the right one.
- Feature 3: no test covers `article-magazine` in the macro `publisher`. The reviewer found no input that reaches it.

### Decisions by the programmer during the build

- Logo sketch D (a rounded key with depth), the macOS icon and the colour `#006465`.
- A ruleset that requires `tests-passed` on `main` and `developer`, without exceptions.
- The conformance checklist is complete, and the two example PDFs in `packs/typewriter-chicago/tests/approved/` are right.
- Where the pack has a choice, it follows the guide. The decisions are in `requirements.md`.

### Deviations from the plan

- **No indent at the top of a page (task 3.4) is dropped**, as agreed for the case that it is unstable: 7 of 240 long texts did not settle, and the best variant still failed in 2 of 240.
- Feature 3 was merged before GitHub's macOS jobs had finished; see *Test output*.
- The pack has more files than planned (`bib.typ`, `names.typ`, `tex.typ`, `sources.typ`, `ibid.typ`, `marks.typ`, `indent.typ`, `punctuation.typ`), because Typst can't give a template the names and years before the layout.
- The other known deviations of the pack are at the end of `docs/chicago-conformance-checklist.md`.

### Cleanup after the reviews

The programmer asked whether the helpers of the pack tests were structured well, and approved a cleanup. Only tests changed, not the pack:

- The helpers for tests with sources existed three times and are now shared.
- `citations.rs` (1705 lines) is split into six files by subject. The lines inside the tests are the same, and the checklist links to the new files.
- The reader of PDFs has 8 tests of its own. They passed at once, and each of 14 deliberate faults made at least one fail.

An independent agent reviewed this cleanup on 2026-12-23, during replanning. It found no test or assertion that was lost or weakened.

### Changes during replanning (2026-12-23)

The programmer reviewed the phase and had no requested changes. They approved a fix for an open finding and an extra test for *ibid.*:

- **A citation next to a name in the sentence keeps its parentheses:** "Clifford (1997) (The Guardian 2016)". The template now prints every name itself. An author without a year no longer leaves "()".
- **Set rules on `cite`:** `form` and `supplement` in a `#set cite(…)` no longer stop the document from compiling. The first version of the fix above caused this for authors and editors; the review found it.
- **A random test for *ibid.*** (`random_ibid.rs`): 360 series of citations with fixed seeds, compared with separate rules. It found no *ibid.* that points to the wrong work, but two other bugs: the letter of a year was also printed after the pages, "(1983b, 5b)", and a repeated citation in a list with typed numbers stopped the document from compiling. Both are fixed.
- **Deviations 6 and 7** in the conformance checklist: the programmer decided to leave these cases of neighbouring citations as they are.
- **Constitution:** acceptance criteria for P2.1, P2.2 and P2.3, and a rule in `tech-stack.md` to update all parts of Typst together.

Reviews by independent agents that did not write the code:

| Change | Round | Blocking findings | What happened |
|---|---|---|---|
| Name in the sentence | 1 | One: `#set cite(form: …)` stopped the document from compiling | Fixed test-first |
| Name in the sentence | 2 and 3 | None | Smaller findings fixed or documented; merged |
| Random test and its two fixes | 1 | One: no seed or source was shown when a series did not compile | Fixed |
| Random test and its two fixes | 2 | None | Two texts in the checklist completed. Not changed: if series fail only together, the test doesn't say which 60 |

Test output after these changes, on macOS: style pack 199 of 199, Rust core 24 of 24, Flutter app 15 of 15, real app 1 of 1, and `just lint` without problems.

**Merge into `developer`:** on the last commit (`09f697e`), GitHub had no machine for `test (macos-15)` in three attempts, so that job never started. All other jobs were green, including the start of the app on macOS. Every test passed on the programmer's Mac on the same commit. With the programmer's approval, the rule `require-tests` was off for a moment to merge pull request 6, and was then turned on again unchanged. After the merge, all checks passed on `developer` on that Mac.

### Fixes after the merge (2026-12-23)

An extra check of phase 1, by planting faults, found gaps in the tests and bugs in the pack. They are fixed on the branch `2026-12-22-foundation-spec-pack-bugs`:

- **Word count:** a word with a raised, lowered, struck or overlined part, or with a box in it, counts once. Terms, stacks and boxes with a width count apart. The word for a heading in references doesn't count.
- **Names with *'t*:** "Van 't Hof" is sorted under H, also with a curly apostrophe, a tie before *'t*, extra braces or a `.yml` file. Editors and translators get a curly apostrophe too.
- **Names with an apostrophe:** "O'Brien" and "D'Arcy" are the same person with a straight and a curly one.
- **Initials** have a space between them: "(M. L. King 1961)". A line can break there.
- **Title page:** an empty student number or subtitle leaves nothing behind.
- **Tests:** `assert_contains` ignored all spaces, so no test could see a missing or extra one. Now it does.

Decisions by the programmer:

- The source of a quotation never counts as words, typed or as a citation. This is now in `requirements.md`.
- Only faults caused by a change, or that can lose work, block a merge. Older faults go on a list for the programmer.

Reviews by independent agents that did not write the code:

| Change | Round | Blocking findings | What happened |
|---|---|---|---|
| First part (up to `73f55a1`) | 1 | One, caused by a fix: the space after a comma before *'t* was lost | Fixed test-first |
| First part | 2 | None caused by the branch; two older faults: the apostrophe of editors, and the tie after *'t* | The first is fixed in the last part, the second is in the README |
| Last part (up to `e11f7eb`) | 1 | None | It planted 11 faults. One that a user would see was not caught: first names of editors in italics. A test now covers it; that test had no second review |

Older faults, not fixed. The programmer still has to decide on these:

- `Garc{\'\i}a` in a `.bib` file is printed wrongly, without a warning. `{\'{\i}}` works.
- `King, M.L.` without a space gives "(M. King 1964)" when authors share a surname: the second initial is lost.
- `'T` with a capital gives an opening quote, also for editors and translators, where it was a straight one before. The README says to type a small letter. ``van `t Hof`` has the same problem.
- A formula in the name of an editor is printed as typed, with the dollar signs.
- `student-number: [ ]`, with only a space, still leaves an empty line.

Test output at `e11f7eb`, on macOS: style pack 237 of 237, Rust core 26 of 26, Flutter app 15 of 15, real app 1 of 1, and `just lint` without problems. The commits after it add one test and change only documents.

Ready to merge when:

- [x] The review has no blocking findings
- [ ] The automated test run on the pull request is green
- [ ] The programmer repeated manual checks 6 and 8, because the pack changed after they approved it
- [ ] The programmer approved the merge

TDD: 43 commits add or change a test, and 26 of them failed first. These passed at once:

| Requirement | Test | Why it passed at once | How it was checked | Commit |
|---|---|---|---|---|
| P1.1 | a colour of 8 digits; shortcuts that are not a table | The code already handled them | Accepted more digits and left out the check for a table | ff867f1 |
| P1.3 | an empty title or author is missing too | Already handled | Accepted "" and [] in turn | 0ef871a |
| P1.3 | markup inside a word does not split it | Already handled | Left out each of 7 kinds of markup in turn | d8dd41d |
| P1.3 | a prefix of several words is ignored when sorting | Already handled | Removed each of 13 prefixes in turn | 725bd4b |
| P1.1 | a new shortcut keeps the others in an inline table | Already handled, but not covered | Accepted only a normal table | 4f881fe |
| P1.3 | the source of a quotation is not part of its first word | The fix for terms covers it | Joined the fields without a space. Later replaced, by the decision above | cf24209 |
| P1.3 | a number counts as a word | Already handled | Counted only pieces with a letter | a6d4259 |
| P1.3 | a table of contents with a title of the writer does not count | Already handled | Counted the words in an outline | 8aa0469 |
| P1.3 | a prefix with a curly apostrophe is ignored when sorting | Already handled | Recognised only a straight one | 2d01201 |
| P1.3 | a name with Van 't has one place, dash, letters and initials | The fixes for sorting cover it | Left out the braces around the prefix | 3dda422 |
| P1.3 | a prefix with 't of a second author is ignored when sorting | Already handled, but not covered | Marked only the first name of a list | 7b16d9b |
| P1.3 | an organisation with Van 't in a YAML file keeps its name | Already handled, but not covered | Gave a name without a comma a prefix too | 2ae421f |
| P1.3 | every preposition before 't is ignored when sorting | Already handled, but not covered | Left out each of the 9 in turn | af51776 |
| P1.3 | a prefix from the list can have a curly apostrophe | Already handled, but not covered | Recognised only a straight one | 08821b0 |
| P1.3 | a line can end at a space, after a hyphen or inside a URL | The old helper ignored all spaces | Joined the lines with a space | 74def48 |
| P1.3 | initials of a hyphenated name keep the hyphen | The style already did this | Set `initialize-with-hyphen="false"` | 246c207 |
| P1.3 | only the title of the book of a chapter is in italics | Already right, but not covered | Put the marks for italics around the first name of an editor | 3ec1c62 |

In every check the test failed.

### Manual checks

The programmer went through all eight checks and approved them on 2026-12-23.

Before that, the programmer asked Claude to do check 6. Claude made a short essay and a thesis with the installed template and the real Times New Roman, with 14 of the guide's own example references, and compared them with the guide.

- Check 6: the layout of both variants follows the checklist, apart from deviation 1. It is visible in the thesis: a paragraph at the top of page 6 is indented.
- Check 7: the font in the PDFs is Times New Roman.
- Check 8: 13 of the 14 references match the guide. The other one has the pages 403–5 where the guide has 403–405; this is choice 7 in the checklist.
- Page numbers in a citation appear as the writer types them. The guide itself uses both 242–55 and 113–114.

### Known limits

- `settings.toml`: comments inside a multi-line `recent-projects` or above an invalid `shortcuts` value are lost; a symbolic link is replaced by a file; the app doesn't tell the user that a damaged file was set aside; the file after a damaged one gets default permissions; two running copies of the app share the name of the temporary file.
- The Linux start check doesn't recognise an error window; the screenshots show it. On Wayland the icon comes from the desktop file, which is part of P3.8.
- Pack: *ibid.*, letters and initials need `bibliography(read(…, encoding: none))`; without it, there is a clear error. Two works by one author without a year can't be told apart. The README lists the rest.
- Pack: citing only the year of a work without a year prints "(no date, 6)" or "(zonder datum, 6)". *Ibid.* leaves out pages that come from a `#set cite(supplement: …)` rule. With another citation style than Chicago, the letters after a year can be wrong.
- Pack: its reader copies rules of Typst 0.15.1. The tests in `entries.rs` must pass on every update of Typst.

### For yannick-replanning

These points were handled on 2026-12-23, in `roadmap.md` and `tech-stack.md`.

- `roadmap.md`, P1.3, still asked for no indent at the top of a page.
- GitHub often had no `macos-15` machine, which cancelled the jobs and blocked merging, sometimes for hours. Another version of macOS, or a rule for this case, needs a decision.
- A document with 1500 sources and 150 citations takes about 4.4 seconds to compile. That matters for the live preview.
- `.claude/settings.json` has changed: the programmer removed the rule that asks before `gh api` on purpose, because it got in the way of work on feature and spec branches. The rules in `CLAUDE.md` for `main`, `developer` and the GitHub settings still apply.

### Not tested

- Online editors and other versions of Typst. The automated tests use the bundled fonts; the real Times New Roman was only checked by hand.
- macOS 14, the oldest version the app supports: GitHub used macOS 15, and the programmer's Mac runs macOS 27.
- Original exports of Zotero, Mendeley and JabRef; the reviewer wrote files in their style.

### TDD evidence

Taken from the commits. "Not red first" marks a test that passed at once; unless the row says otherwise, it was checked by breaking the code. Long messages are shortened; the full text is in the commit.

#### Features 1 and 2

| Requirement | Test | How it failed first | Test commit | Code commit |
|---|---|---|---|---|
| R-003 | find a forbidden name in file contents | expected status 1, got 0 | 59858b5 | 7c126bd |
| R-003 | ignore case when searching names | expected status 1, got 0 | 8df453c | cc8d8c0 |
| R-003 | find a forbidden name in a file name | expected status 1, got 0 | c83e460 | 19ceea7 |
| R-003 | refuse to run without a list of names | expected status 2, got 0 for a missing and for an empty list | 4118c89 | 3f74bb5 |
| R-003 | ignore spec/ and pass on a clean repository | Not red first: Both passed at once, because the search already excluded spec/. Checked by breaking the script: without the exclusion the first fails (expected 0, got 1… | 1fa5e6c | – |
| P1.1 | every crate exists with a README | 12 crates and 13 READMEs missing | 1df4ce2 | 332de41 |
| P1.1 | the bridge has a module for every area | all 12 modules missing | 5e2eb1b | c0b6a5d |
| P1.1 | data directory matches the platform and the app ID | assertion `left == right` failed left: None right: Some("/Users/yannick/Library/Application Support/io.github.Yannick013024.TypeWriter") | 8f986ab | 4d0dfda |
| P1.1 | the base directory can be replaced | assertion `left == right` failed left: Some("/Users/yannick/Library/Application Support/io.github.Yannick013024.TypeWriter") right: Some("/elsewhere/io.github.Yannick0… | d0571df | 1ec4bff |
| P1.1 | first launch creates settings.toml with defaults | assertion `left == right` failed left: "" right: "version = 1\ntheme = \"system\"\nseed-color = \"system\"\nlanguage = \"system\"\nlog-level = \"info\"\nbeta-updates =… | 67ae9b5 | d97708d |
| P1.1 | every settings key is read | assertion `left == right` failed left: Settings { theme: System, seed_color: System, language: System, log_level: Info, beta_updates: false, git_enabled: false, editin… | 44bd603 | 377ff2e |
| P1.1 | an invalid setting falls back to its default | assertion `left == right` failed: seed-color = "#00695" left: Settings { theme: System, seed_color: Rgb(1685), language: System, log_level: Info, beta_updates: false,… | 61224b0 | 1b65c74 |
| P1.1 | every settings key survives a round trip | assertion `left == right` failed left: Settings { theme: System, seed_color: System, language: System, log_level: Info, beta_updates: false, git_enabled: false, editin… | 243e366 | c0a4e02 |
| P1.1 | a write keeps comments and unknown keys | assertion `left == right` failed left: "# My settings\nversion = 1\ntheme = \"dark\"\nseed-color = \"#00695C\"\nlanguage = \"system\"\nfrom-the-future = [1, 2]\nlog-le… | db007e2 | 02cdcb8 |
| P1.1 | a damaged settings file is set aside | called `Result::unwrap()` on an `Err` value: TomlError { message: "string values must be quoted, expected literal string", input: Some("theme = "), keys: [], sp PASS [… | d325ee4 | 58ec7e9 |
| P1.1 | keep every damaged settings file | assertion `left == right` failed left: ["third =", "", ""] right: ["first =", "second =", "third ="] | d0a2af2 | 7283af9 |
| P1.1 | never overwrite settings from a newer version | Ok(()) PASS [ 0.018s] ( 8/10) tw-platform::settings an_invalid_value_falls_back_to_the_default_of_that_key | df0e15e | 5e4821a |
| P1.1 | start without a writable settings file | an_unreadable_file_gives_defaults_and_is_left_alone saving_in_a_read_only_directory_is_an_error called `Result::unwrap()` on an `Err` value: Os { code: 13, kind: Permi… | b2bfac8 | b2bbce1 |
| P1.1 | settings are written in one step and reading changes nothing | Not red first: Both passed at once. Checked by breaking the code: writing in place and writing during a read each made the matching test fail. | d241052 | – |
| P1.1 | starting the app gives a version and creates the settings | starting_the_app_gives_its_version assertion `left == right` failed left: "" right: "0.1.0" (temporary file) was not created ──────────── | 9371734 | 8dc64ff |
| P1.1 | a settings problem reaches the app | Not red first: Passed at once. Checked by dropping the problem in start_app: the test failed. | 9d65847 | – |
| P1.1 | the window shows the name and version | expected exactly one text 'TypeWriter', found none | df8d451 | 3a799f6 |
| P1.1 | a failing core gives a readable error | expected a text with 'TypeWriter could not start', found none | d8acdd1 | e29c745 |
| P1.1 | a settings problem is shown | expected a text with 'disk is full', found none | c2c64ed | 64ac5cc |
| P1.1 | the real app starts with the version from Rust | Not red first: Passed at once, because the widget and bridge tests came first. Checked by returning a wrong version from Rust: expected 'Version 0.1.0', found none. | 53fa58a | – |
| R-002 | the pack tests use Typst 0.15.1 | found "" instead of "typst 0.15.1" | 905098b | 700f7c6 |
| P1.1 | a comment above a changed setting survives | assertion `left == right` failed left: "theme = \"dark\"\n\n[shortcuts]\n\"file.export\" = \"B\"\n" right: "# I like dark\ntheme = \"dark\"\n\n[shortcuts]\n# export\n\… | f941c0b | 7998e8b |
| P1.1 | a write keeps the file permissions | assertion `left == right` failed left: "644" right: "600" | 8c83ed5 | b7a675c |
| R-003 | the name check fails when git fails | expected status 2, got 0 with a damaged git index | d9e77fb | dff6880 |
| P1.1 | every bridge module is compiled | Not red first: Passed at once. Checked by removing one module from mod.rs: the test failed with 'no pub mod check;'. | e5e7681 | – |
| P1.1 | a leftover temporary file does not block saving | Err(Write { path: (temporary file) source: Os { code: 13, kind: PermissionDenied, message: PASS [ 0.019s] ( 4/18) tw-platform::settings a_file_from_a_newer_version_is_… | 4212382 | d9ec48c |
| R-003 | the name check fails when the list can't be read | Not red first: Passed at once. Checked by treating every git grep error as 'nothing found': expected status 2, got 0. | 80c7d76 | – |
| P1.2 | the logo is a valid SVG | expected exit code 0 from Typst, got 1 for an unfinished file | fabdba1 | 8143016 |
| P1.2 | the logo needs no fonts or other files | Not red first: Passed at once. Checked by adding a text element: the test failed. | f2f291c | – |
| P1.2 | Linux has a PNG icon of every size | expected (16, 16), got null: no such icon | 94b79cc | 9e8898e |
| P1.2 | Linux has a scalable icon | expected the text of logo.svg, got null: no such icon | 1f6939d | 0cc4531 |
| P1.2 | the macOS icon holds every size | expected the sizes 16 to 1024, got none: no such file | 8064b69 | 5f3e3de |
| P1.2 | the macOS app has the TypeWriter icon | app_icon_128.png is still the icon of the Flutter template | 5522020 | 4a624f3 |
| P1.2 | compare the macOS app icon by its pixels | with the template icon the largest difference is far above 2 | 9a6092b | 4a624f3 |
| P1.2 | the macOS icon fills the standard shape | expected opacity 255 at the side, got 0. macOS drew the icon small on a dark tile of its own | 830915d | 6d08048 |
| P1.2 | the brand colour schemes are documented | expected five documented colours, got none: no such file | 1ec2b2d | e483213 |
| P1.2 | the brand schemes have readable contrast | Not red first: Passed at once, because Material 3 guarantees it. Checked with two weaker text colours in the README: both tests failed. | ae3dae9 | – |
| P1.2 | the Linux window has the TypeWriter icon | see the next commit; this check can only run on Linux, so CI shows it | bc2b79e | 67c8e3b, ae06dbd |
| P1.2 | every icon shows the current logo | Not red first: Passed at once. Checked with the template icon at 32 px, a damaged PNG of 48 px, a new colour without new PNGs and an outside link in the Mac logo: each… | 9671eee | – |

#### Feature 3

| Requirement | Test | How it failed first | Test commit | Code commit |
|---|---|---|---|---|
| P1.3 | the manifest describes both variants | error: dictionary does not contain key "package" ┌─ main.typ:3:28 │ 3 │ #assert.eq(manifest.package.name, "typewriter-chicago") │ ^^^^^^^ | 0615cb2 | e698e4e |
| P1.3 | an unknown variant is an error | the document should not compile: (temporary file) | f92da02 | 8cbd673 |
| P1.3 | a missing title is an error | the document should not compile: (temporary file) | 872c155 | aec56e7 |
| P1.3 | a missing author is an error | the document should not compile: (temporary file) | c290a69 | c382fc3 |
| P1.3 | the title has its own page | no line with "Reizen en regels" in: De tekst begint hier. | 46bf677 | 2d84ef6 |
| P1.3 | the title is larger than the text | title 12.539999999999992, text 12.539999999999992 | 3bcdf43 | c72c8c2 |
| P1.3 | the title is bold | (the PDF as XML, without bold text) | 5a8015f | 8348cd7 |
| P1.3 | the subtitle has a size between title and text | no line with "Een ondertitel" in: Reizen en regels Tekst. | 378f96c | 3679a21 |
| P1.3 | the title page shows the author | no line with "Sam Voorbeeld" in: Reizen en regels Tekst. | 96c6d71 | 52e7d1c |
| P1.3 | the title page shows the student number | no line with "Studentnummer: s0000000" in: Reizen en regels Sam Voorbeeld Tekst. | 645070c | d29c0f3 |
| P1.3 | a missing student number leaves out its line | Not red first: Passed at once. Checked by always printing the line: the test failed. | 7e4ad16 | – |
| P1.3 | the text is 12 pt Times or its free equivalent | &lt;text top="68" left="71" width="89" height="13" font="11 LibertinusSerif">Tekst van het essay.&lt;/text> | e744ba6 | ccc4bee |
| P1.3 | lines are 20.7 pt apart, without blank lines between paragraphs | found 15.744019999999992 instead of 20.7 | bb21f64 | 4d60d1b |
| P1.3 | pages are A4 with margins of 2.54 cm | found 70.86614 instead of 72 | 601f9ce | f14b417 |
| P1.3 | pages after the title page are numbered | assertion `left == right` failed left: ["Een."] right: ["Een.", "2"] | 45972d7 | 1240ea9 |
| P1.3 | justified text is an option | the lines end at 518.3, not at the right margin of 523.3 | 9294760 | b334dd4 |
| P1.3 | a paragraph after another is indented | found 72 instead of 108 | 77cd07b | d94a9f4 |
| P1.3 | the first paragraph after a heading is not indented | Not red first: Passed at once: Typst indents only paragraphs that follow another one. Checked by indenting all paragraphs: the test failed. | 3cc03c6 | – |
| P1.3 | a heading has the size of the text | found 16.799999999999997 instead of 12 | 4413296 | 0d4e106 |
| P1.3 | a blank line precedes a heading | the heading and the text after it take less than 3 x 20.7 pt | 6f2c763 | 7ba3e45 |
| P1.3 | subsection headings are italic | (the PDF as XML, without bold text) | 0016c95 | 33e3400 |
| P1.3 | an essay has no page breaks, contents or heading numbers | Not red first: Passed at once. Checked by adding numbers and page breaks: both failed. | 34195c8 | – |
| P1.3 | chapters and sections of a thesis are numbered | left: ["Methode", "Aanleiding", "Detail"], right: ["2 Methode", "1.1 Aanleiding", "Detail"] | 1af5afd | e4660a2 |
| P1.3 | section headings of a thesis are bold | (the PDF as XML, without bold text) | a1d6db0 | 6cb7db7 |
| P1.3 | a thesis has a table of contents | assertion `left == right` failed left: "1 Inleiding" right: "Inhoudsopgave" | 8edbe9b | db7bb9c |
| P1.3 | every chapter starts on a new page | assertion `left == right` failed left: 3 right: 4 | f1bee88 | 24209b8 |
| P1.3 | the language changes the words of the template | assertion `left == right` failed left: "Studentnummer: s0000000" right: "Student number: s0000000" | 97b30e5 | be4d9cd |
| P1.3 | fail on unexpected warnings of Typst | Not red first: a stricter check for all tests; the commit gives no explanation | b51a9b8 | – |
| P1.3 | a paragraph at the top of a page is not indented | indented at the top of a page: Line { page: 18, left: 108.0, right: 488.304, top: 72.204, bottom: 84.204, text: "Alinea Lorem ipsum dolor sit amet, consectetur adipisc… | 02859b5 | 816e060 |
| P1.3 | a paragraph does not jump between two pages | warning: unknown font family: times new roman ┌─ @local/typewriter-chicago:1.0.0/lib.typ:49:17 │ 49 │ set text(font: ("Times New Roman", "TeX Gyre Termes", "Liberation… | 353be45 | 8ca7f68 |
| P1.3 | a quotation has single quotation marks | assertion `left == right` failed: nl left: "Zij zegt: “Jan’s reis”." right: "Zij zegt: ‘Jan’s reis’." | e933d41 | 642d19c |
| P1.3 | quotations inside a quotation alternate | assertion `left == right` failed left: "‘een ‘twee ‘drie’’ vier’" right: "‘een “twee ‘drie’” vier’" | 024e168 | 3d6e63c |
| P1.3 | a block quotation is indented on both sides | found 84 instead of 108 | b1a394c | 3587853 |
| P1.3 | a blank line surrounds a block quotation | found 40.80005000000001 instead of 41.4 | 7d2f8e1 | 4b5a214 |
| P1.3 | block quotations have no marks and quotations are upright | Not red first: Both passed at once. Checked by adding marks and italics to block quotations: both failed. | 335e28a | – |
| P1.3 | cite a book in the text and in the bibliography | book_in_the_text expected "(Pollan 2006, 99–100; Pollan 2006)" in: Reizen en regels Sam Voorbeeld [1, 99-100], [1] Bibliography [1] M. Pollan, The Omnivore&apos;s Dile… | be1ae8e | 5e89453 |
| P1.3 | cite two authors | two_authors expected "(Ward and Burns 2007, 52)" in: Reizen en regels Sam Voorbeeld (Ward, Burns 2007, 52) Bibliography Ward, Geoffrey C., Ken Burns. 2007. The War: An… | 7b39986 | 70a19a2 |
| P1.3 | two authors in Dutch are joined with en | Not red first: Passed at once: Typst knows the Dutch word. Checked by leaving out the word between the names: the test failed. | 2993f94 | – |
| P1.3 | shorten four or more authors in the text | expected "(Barnes et al. 2010, 4) and (Barnes, Cole, and Dunn 2011)" in: Reizen en regels Sam Voorbeeld (Barnes, Cole, Dunn, and Eden 2010, 4) and (Barnes, Cole, and D… | b9a1ec1 | 3f5855d |
| P1.3 | cite a book by its translator | et_al_is_the_same_in_dutch expected "(Lattimore 1951, 91–92)" in: Reizen en regels Sam Voorbeeld (1951, 91–92) Bibliography 1951. The Iliad of Homer. Chicago: Universi… | d3c5da9 | 6fb5530 |
| P1.3 | name the translator after the title | expected "García Márquez, Gabriel. 1988. Love in the Time of Cholera. Translated by Edith Grossman. London: Cape." in: Reizen en regels Sam Voorbeeld (García Márquez 1… | 61a1a69 | 6ff63ec |
| P1.3 | name a later edition | expected "Jenkins, Richard. 2004. Social Identity. 2nd ed. London: Routledge." in: Reizen en regels Sam Voorbeeld (Jenkins 2004) Bibliography Jenkins, Richard. 2004. S… | 70e0e27 | cb807e8 |
| P1.3 | list a chapter with its book | expected "Kelly, John D. 2010. “Seeing Red: Mao Fetishism and the Moral Economy of War.” In Anthropology and Global Counterinsurgency, edited by John D. Kelly, Beatric… | fa8e14e | 23b67ab |
| P1.3 | a title can end with a question mark | expected "Moss, Kim. 2010. “Why Walk?” In Moving. London: Sage." in: Reizen en regels Sam Voorbeeld (Moss 2010) Bibliography Moss, Kim. 2010. “Why Walk?.” In Moving. L… | 5b07d1f | 24a89ce |
| P1.3 | list an article in a journal | expected "Weinstein, Joshua I. 2009. “The Market in Plato’s Republic.” Classical Philology 104:439–58." in: Reizen en regels Sam Voorbeeld (Weinstein 2009, 440) Biblio… | 8bba607 | 57a4eec |
| P1.3 | name the issue of a journal | expected "American Journal of Sociology 115(2): 405–50." in: Reizen en regels Sam Voorbeeld (Kossinets and Watts 2009) Bibliography Kossinets, Gueorgi, and Duncan J. W… | 33b5bdb | 4c10cc3 |
| P1.3 | list the access date and DOI of an article | expected "405–50. Accessed February 28, 2010. doi:10.1086/599247." in: Reizen en regels Sam Voorbeeld (Kossinets and Watts 2009, 411) Bibliography Kossinets, Gueorgi,… | 942d659 | 4ac31a3 |
| P1.3 | list the URL when there is no DOI | expected "Accessed February 28, 2010. https://example.org/health.html." in: Reizen en regels Sam Voorbeeld (Stolberg and Pear 2010) Bibliography Stolberg, Sheryl Gay,… | d777e62 | 67e1837 |
| P1.3 | list a newspaper article with its day | expected "Stolberg, Sheryl Gay, and Robert Pear. 2010. “Wary Centrists Posing Challenge.” New York Times, February 27. Accessed" in: Reizen en regels Sam Voorbeeld (St… | 06231c8 | 473526a |
| P1.3 | write dates in Dutch | expected "De Gelderlander, 29 april. Geraadpleegd op 2 mei 2014. https:" in: Reizen en regels Sam Voorbeeld (Hoebink 2014) Bibliografie Hoebink, Paul. 2014. “Geen goed… | c584cdc | 0bdac66 |
| P1.3 | cite a newspaper as the author | expected "(The Guardian 2016)" in: Reizen en regels Sam Voorbeeld (2016) Bibliography 2016. “High Birth Rates.” The Guardian, August 25. 2 | 360fe63 | 1723845 |
| P1.3 | list a review with the reviewed work | expected "Kamp, David. 2006. “Deconstructing Dinner.” Review of The Omnivore’s Dilemma, by Michael Pollan. New York Times, April 23." in: Reizen en regels Sam Voorbeel… | fd38ab0 | ecdc8fc |
| P1.3 | list a thesis | expected "Choi, Mihwa. 2008. “Contesting Imaginaires.” PhD diss., University of Chicago." in: Reizen en regels Sam Voorbeeld (Choi 2008) Bibliography Choi, Mihwa. 2008… | 4e627ae | c35e08e |
| P1.3 | list a conference paper | expected "Adelman, Rachel. 2009. “Such Stuff as Dreams Are Made On.” Paper presented at the annual meeting for the Society of Biblical Literature, New Orleans, Louisia… | 2da0db0 | 52b0e18 |
| P1.3 | a conference can have het as its article | a_dutch_conference_keeps_its_own_article expected "Adelman, Rachel. 2009. “Such Stuff as Dreams Are Made On.” Paper presented at the annual meeting for the Society of… | d5b2f72 | 7d323e2 |
| P1.3 | list websites and videos | Not red first: Both passed at once: the note and the URL already exist. Checked by leaving out the note in the style: both failed. | 5c2d6aa | – |
| P1.3 | a surname prefix starts with a capital in a citation | expected "(De Koning 2013, 3)" in: Reizen en regels Sam Voorbeeld (Koning 2013, 3) Bibliography Koning, Anne de. 2013. Dorpen. 2 | 1584936 | 46db741 |
| P1.3 | authors with the same surname get initials | expected "(A. de Koning 2013; M. de Koning 2012; Moss 2011)" in: Reizen en regels Sam Voorbeeld (De Koning 2013; De Koning 2012; Moss 2011) Bibliography Koning, Anne d… | 1d6fdad | b2ad702 |
| P1.3 | initials only for different people that are named | Not red first: Passed at once: the reader of the bibliography file came with the test before. Checked by breaking three of its rules in turn: this test failed each time. | 679b6da | – |
| P1.3 | sort the bibliography by surname | assertion `left == right` failed left: ["Moss, Kim. 2011. Water.", "Koning, Anne de. 2013. Dorpen.", "Koning, Martijn de. 2012. Steden.", "Jansen, Kim. 2010. Vuur. 2"]… | 2622aa1 | 33a5b85 |
| P1.3 | a repeated author becomes a 3-em dash | assertion `left == right` failed left: ["Jenkins, Richard. 1997. Rethinking Ethnicity.", "Jenkins, Richard. 2004. Social Identity.", "Jenkins, Richard, and Kim Abel. 1… | 6e14953 | 4788053 |
| P1.3 | sort groups of authors by surname | assertion `left == right` failed left: "ABCDEF" right: "DABCEF" | a5538f8 | c8695a1 |
| P1.3 | entries of the bibliography have a hanging indent | Not red first: Passed at once: the style asked for it from the start. Typst decides its size (18 pt); the guide names none. Checked by leaving it out of the style: the… | 6a505e0 | – |
| P1.3 | letters after the year follow the order of the titles | expected "(Okely 1983b, 5) and (Okely 1996). Then (Okely 1983a)." in: Reizen en regels Sam Voorbeeld (Okely 1983, 5) and (Okely 1996). Then (Okely 1983). Bibliography… | f733916 | b4f4c0c |
| P1.3 | a YAML bibliography gets letters in title order | expected "(Okely 1983b, 5) and (Okely 1983a)." in: Reizen en regels Sam Voorbeeld (Okely 1983a, 5) and (Okely 1983b). Bibliography Okely, Judith. 1983b. Gypsies. ———.… | be7afd2 | 75a1153 |
| P1.3 | a YAML bibliography gets initials for shared surnames | expected "(A. de Koning 2013; M. de Koning and K. Moss 2012; D. Moss 2011)" in: Reizen en regels Sam Voorbeeld (De Koning 2013; De Koning and Moss 2012; Moss 2011) Bib… | 360c267 | 547d3ac |
| P1.3 | a repeated citation becomes ibid. | expected "Een (Okely 1983, 80–86). Twee (ibid., 82–83). Drie (ibid.)." in: Reizen en regels Sam Voorbeeld Een (Okely 1983, 80–86). Twee (Okely 1983, 82–83). Drie (Okel… | 3e25dee | ff2fd8f |
| P1.3 | when ibid. is not used | Not red first: Both passed at once. Checked by ignoring neighbours, in two ways: the test for citations next to each other failed. | 66a5f35 | – |
| P1.3 | ibid. in footnotes and next to names in the sentence | expected "Okely (1983, 3). Twee (ibid., 4). Okely (1983) en Moss stelt 2011." in: Reizen en regels Sam Voorbeeld Okely (1983, 3). Twee (ibid., 4). (ibid.) en Moss stel… | 831a263 | ec0770b |
| P1.3 | ibid. inside emphasis, lists, quotations and headings | Not red first: Passed at once: the code for containers came with footnotes. Checked by leaving out styled text and by dropping labels: the test failed. | d5f1bbd | – |
| P1.3 | a table has its title above it | error: unknown variable: illustration ┌─ main.typ:3:1 │ 3 │ #illustration(table[Cel], title: [Reizen per jaar]) │ ^^^^^^^^^^^^ | b4b0d8d | 7a3a4f2 |
| P1.3 | a box has its own name and its title above it | error: unexpected argument: kind ┌─ main.typ:3:14 │ 3 │ #illustration(kind: "box", title: [Werkwijze])[Inhoud] │ ^^^^^^^^^^^ | 8b9c92a | 8c6b2f0 |
| P1.3 | figures have their title below and their own numbers | Not red first: Passed at once: Typst numbers each kind separately and puts captions below. Checked by numbering boxes as tables: the test failed. | d6c3f22 | – |
| P1.3 | a source line in both languages | error: unexpected argument: source ┌─ main.typ:3:40 │ 3 │ #illustration(table[Cel], title: [Een], source: [eigen telling]) │ ^^^^^^^^^^^^^^^^^^^^^^^ | 3965b67 | 28a8cd2 |
| P1.3 | citations in a source line have no parentheses | expected "Uit: Moss 2011b, Tabel 4.2, 103" in: Reizen en regels Sam Voorbeeld Tekst (Moss 2011b). Tabel 1: Een Cel Uit: (Moss 2011b, Tabel 4.2, 103) | 9f19436 | 0b5a6cc |
| P1.3 | blank lines around an illustration, and an explicit kind | a_table_inside_something_else_can_be_marked_as_a_table assertion failed: (top(&pdf, "Tabel 1") - top(&pdf, "Voor.") - 2.0 * 20.7).abs() &lt; 0.5 no line "Tabel 1: Een"… | c9e906b | 3e2c9dc |
| P1.3 | the title page shows the number of words | no word count | f670657 | 4c44e5c |
| P1.3 | a count from the editor comes first | assertion `left == right` failed left: 3 right: 1234 | 9efae49 | ba98eb7 |
| P1.3 | which parts of the text count as words | assertion `left == right` failed left: 746 right: 32 | b11aa2d | 94f03ca |
| P1.3 | a misspelled argument is an error | the document should not compile: (temporary file) | 783a546 | 9a1ff1d |
| P1.3 | typst init gives starter documents that compile | the_starter_document_of_an_essay_compiles error: template directory does not exist (at (temporary file) stdout ─── error: template directory does not exist (at (tempor… | 274c5a7 | 7c556ad |
| P1.3 | a long thesis has a stable layout | warning: unknown font family: times new roman ┌─ @local/typewriter-chicago:1.0.0/lib.typ:143:17 │ 143 │ set text(font: ("Times New Roman", "TeX Gyre Termes", "Liberati… | 495bced | 24ba6f5 |
| P1.3 | a heading without a number starts at the margin | found 75.6 instead of 72 | abb786d | c90d2dc |
| P1.3 | a source line directly follows the table | 46.39994999999999 pt | e582d63 | c8fb658 |
| P1.3 | page ranges in a Dutch bibliography have a dash | expected "Walton, 67–83." in: Reizen en regels Sam Voorbeeld Aantal woorden: 0 (Kelly 2010) Bibliografie Kelly, John D. 2010. “Seeing Red: Mao Fetishism and the Moral… | 0288a89 | 3ee8687 |
| P1.3 | the original year of a classic follows the publisher | expected "Pacific. London: Routledge. (1922)." in: Reizen en regels Sam Voorbeeld Word count: 0 (Malinowski 1989) Bibliography Malinowski, Bronislaw. 1989. Argonauts o… | 53c7285 | 291af75 |
| P1.3 | a title that ends with a full stop | expected "“Paths etc.” In Moving." in: Reizen en regels Sam Voorbeeld Word count: 0 (Moss 2010) Bibliography Moss, Kim. 2010. “Paths etc..” In Moving. London: Sage. | 308de8e | 7324205 |
| P1.3 | only cited works, and a review without a title | Not red first: Both passed at once. Checked by always printing quotation marks and by citing a work invisibly that the text does not cite: they failed. | c9bef50 | – |
| P1.3 | the starter bibliography shows an access date | expected "Geraadpleegd op 28 februari 2010. doi:10.1086/599247." in: Titel van je scriptie Een ondertitel, als je die wilt Je naam Studentnummer: s1234567 Aantal woord… | c71538c | 6a83786 |
| P1.3 | an invisible citation does not interrupt ibid. | expected "Een (Okely 1983). (Smit in Moss 2011, 27) Twee (ibid.)." in: Reizen en regels Sam Voorbeeld Aantal woorden: 7 Een (Okely 1983). (Smit in Moss 2011, 27) Twee… | 1d6dd75 | d991d62 |
| P1.3 | the starter documents look as approved | the_thesis_looks_as_approved can't draw "/Users/yannick/TypstStudioPro-worktrees/2026-12-22-foundation-spec-feature3-typewriter-chicago/packs/typewriter-chicago/tests/… | c243ba6 | a25ac9e |
| P1.3 | approved pages of both starter documents | The approved pages for the test before it; checked by changing the line distance | a25ac9e | – |
| P1.3 | a stricter comparison with the approved pages | Not red first: a stricter comparison, completed in 9283054 | ed3057b | – |
| P1.3 | every item of the checklist names its check | not checked: \| T-01 \| Is the title on the first page, bold and larger than the body text? \| \| | d9a9955 | fc5463c |
| P1.3 | notice one changed heading in the approved pages | Not red first: The limit of commit ed3057b was still too high: an upright instead of an italic heading passed. Now the test for the thesis fails on it. | 9283054 | – |
| P1.3 | correct the test of invisible citations | every_item_names_an_existing_test_a_manual_check_or_a_deviation no test ibid::an_invisible_citation_does_not_count: \| C-12 \| Does a source within a source name both,… | 3546a97 | 1d36f9b |
| P1.3 | a block quotation shows its source | expected "Een lang citaat. (Moss 2011, 33)" in: Reizen en regels Sam Voorbeeld Aantal woorden: 10 Een (Okely 1983, 5). Een lang citaat. Daarna (ibid., 34). | 4f7c6ea | 00d0a4c |
| P1.3 | a quotation in the text shows its source | expected "Een ‘los woord’ (Moss 2011, 33). Twee (ibid., 34)." in: Reizen en regels Sam Voorbeeld Aantal woorden: 4 Een ‘los woord’. Twee (ibid., 34). Bibliografie Moss… | 16c15d9 | 90b8ef7 |
| P1.3 | a complete citation after text inside context | expected "Twee (Moss 2011, 6). Drie (Okely 1983, 7). Vier (ibid.)." in: Reizen en regels Sam Voorbeeld Aantal woorden: 3 Een (Okely 1983, 5). Twee (Moss 2011, 6). Drie… | 69349c3 | 61df4f2 |
| P1.3 | only a hyphen between numbers becomes a dash | expected "(Okely 1983, 12–14, eind-noot 4, A-1)" in: Reizen en regels Sam Voorbeeld Aantal woorden: 2 Een (Okely 1983, 12–14, eind–noot 4, A–1). Twee (ibid., 15–16, ei… | bdfb3a8 | bcdc7ef |
| P1.3 | a bibliography by file name is an error | the document should not compile: (temporary file) | 7a97596 | 1bfd49c |
| P1.3 | letters follow the order of the bibliography | assertion `left == right` failed left: ["Vos, Ina. 2001d. Amsterdam en zijn dorpen.", "———. 2001e. Één dorp.", "———. 2001a. molens.", "———. 2001c. Örebro.", "———. 2001… | 5910d04 | 82043d4 |
| P1.3 | many groups of works get letters | expected "(NameD 2001b, 1). (NameD 2001a, 1)." in: Reizen en regels Sam Voorbeeld Word count: 0 (NameA 2001b, 1). (NameA 2001a, 1). (NameB 2001b, 1). (NameB 2001a, 1).… | 1c13500 | da54a2f |
| P1.3 | a year on its own has its letter | Not red first: Passed at once: it came with the letters, because Typst did this before. Checked by leaving out that line: the test failed. | a471a33 | – |
| P1.3 | repeated editors and translators become one dash | expected "Aa, Piet, en Klaas Bb, red. 1990. Ta. ———, red. 1995. Tb." in: Reizen en regels Sam Voorbeeld Aantal woorden: 0 (Aa en Bb 1990), (Aa en Bb 1995), (Cc, Dd, en… | aae4d2a | 97f38e5 |
| P1.3 | curly quotation marks and apostrophes in entries | expected "(O’Brien 2001), (Moss 2002), (’t Hart 2003), (L’Express 2004)" in: Reizen en regels Sam Voorbeeld Word count: 0 (O'Brien 2001), (Moss 2002), ('t Hart 2003),… | 4e09e58 | 34cdc8a |
| P1.3 | dots and apostrophes in titles and URLs stay | Not red first: Passed at once: the change before this one solved it. Checked by adding a full stop after a full stop: the test failed. | 9cc0ebf | – |
| P1.3 | an edited collection is a book | expected "Clifford, James, and George E. Marcus, eds. 1986. Writing Culture. Berkeley: University of California Press." in: Reizen en regels Sam Voorbeeld Word count:… | 4a9bb86 | 3df0f4a |
| P1.3 | an article without a volume keeps its issue and pages | expected "“T.” Etnofoor, no. 2: 11–29. Nameb" in: Reizen en regels Sam Voorbeeld Word count: 0 (Namea 2019), (Nameb 2019), (Namec 2019), (Named 2019), (Namee 2019) Bib… | 42ebaff | c2ce5c3 |
| P1.3 | a report names its institution | expected "Moss, Kim. 2001. Water. Geneva: World Health Organization." in: Reizen en regels Sam Voorbeeld Word count: 0 (Moss 2001) Bibliography Moss, Kim. 2001. Water.… | ac2eddd | 2ecf9be |
| P1.3 | a conference paper names the book it is in | expected "“Water.” In Proceedings of the Rivers Meeting, edited by Els Aal, 12–20. London: Sage." in: Reizen en regels Sam Voorbeeld Word count: 0 (Moss 2001; Smit 200… | 0e8370f | 5dcdc29 |
| P1.3 | cite a website by its organisation | expected "(World Health Organization 2001)" in: Reizen en regels Sam Voorbeeld Word count: 0 (Water 2001) Bibliography Water. 2001. https://example.org/water. | ce72840 | 29f4ee4 |
| P1.3 | accents, initials, italics and order of titles | Not red first: All passed at once: the new reader and markers solved the accents (N1), and the rest already worked but was untested. Checked with eight mutations that… | 6332aca | – |
| P1.3 | articles, chapters and websites from YAML | Not red first: Passed at once; this route was never tested. Checked by leaving newspaper articles and chapters out of the style. | 841eeb0 | – |
| P1.3 | ibid. in blocks, grids, the font list and page breaks | Not red first: All passed at once; mutations here went unnoticed before. Checked with seven mutations, each of which now makes a test fail. | 0db52e8 | – |
| P1.3 | no initials because of a work that is not cited | expected "(Moss 2011), (De Koning 2013)" in: Reizen en regels Sam Voorbeeld Word count: 0 (Moss 2011), (A. de Koning 2013) Bibliography Jansen, Kim. 2010. Vuur. | 3d98792 | b90cccf |
| P1.3 | an invisible citation leaves no trace | expected "(Smit in Moss 2011, 27) (Okely 1983, 9). Twee" in: Reizen en regels Sam Voorbeeld Aantal woorden: 6 (Smit in Moss 2011, 27)(; Okely 1983, 9). Twee (Okely 198… | 5e83a5f | 2d87fd2 |
| P1.3 | no marks of the style stay behind | "Reizen en regels\nSam Voorbeeld\nWord count: 0\n(Moss 2001; Moss 2002; Leaflet )\nBibliography\nLeaflet. .\nMoss, Kim. 2001. \u{e00c}The 𝑎\n2\nRule\u{e00d}.\n———. 200… | b7e59c7 | 8e94a60 |
| P1.3 | a work without a year has no empty places | Reizen en regels Sam Voorbeeld Word count: 0 (Moss ), (Moss 2001), (Leaflet ). Bibliography Leaflet. . https://example.org/x. Moss, Kim. 2001. Water. | c2384c8 | bda38bb |
| P1.3 | a .bib file is read like Typst reads it | expected "(Moss 2001a), (Moss 2001b), (Moss 2001c), (Moss 2001d), (Moss 2001e)." in: Reizen en regels Sam Voorbeeld Word count: 0 (Moss 2001a), (Moss 2001b), (Moss 200… | 4e2ce4d | cd122c5 |
| P1.3 | an entry that the template can't read is an error | error: failed to parse YAML (found character that cannot start any token, while scanning for the next token at 1:1) ┌─ @local/typewriter-chicago:1.0.0/sources.typ:118:… | cf6fd41 | e8c04ff |
| P1.3 | a prefix such as 'De' or "'t" is ignored when sorting | Berg, Jan Van den in [ "Adams, A. 2001. T.", "Casteele, Jan van de. 2001. T.", "Boeck, Filip De. 2001. T.", "De Wereld. 2001. T.", "Hall, B. 2001. T.", "Hoek, C. 2001.… | b0aca68 | 5785d42 |
| P1.3 | a date gives the year that Typst prints | assertion `left == right` failed: [ "Ree, A. 2001a. Ta. P.", "———. 1999b. Tb. P.", "———. 2001. Tc. P.", "———. 2003. Td. P.", "———. 2003. Te. P.", "———. 2004a. Tf. P.", | 022f36b | c4b14f3 |
| P1.3 | an entry takes its editor and year from another one | expected "(Pot 2001a), (Pot 2001b), (Pot 2001c), (Pot 2001d), (Pot 2001e), (Pot 2001f)" in: Reizen en regels Sam Voorbeeld Word count: 0 (Pot 2001), (Pot 2001), (Pot 2… | 444d4a4 | 40d20e2 |
| P1.3 | a YAML file is read like Typst reads it | expected "(Pot 2011a), (Pot 2011b), (Pot 2011c), (Bundel 2011)," in: Reizen en regels Sam Voorbeeld Word count: 0 (Pot 2011a), (Pot 2011), (Pot 2011b), (Bundel 2011c),… | d22c6a4 | 1c9dea7 |
| P1.3 | the place of a work without people | expected "(Molens 2001b), (Nieuwe Molens 2001), (Molens 2001a), (Ons Huis 2001)," in: Reizen en regels Sam Voorbeeld Word count: 0 (Molens 2001), (Nieuwe Molens 2001),… | 509758e | 8694fee |
| P1.3 | an empty field is like a missing one | error: type none has no method `replace` ┌─ @local/typewriter-chicago:1.0.0/punctuation.typ:7:13 │ 7 │ let text = text 8 │ │ .replace("``", "“") | 6b83312 | 3878fec |
| P1.3 | an entry without any name is an error | an_entry_without_a_name_or_title_is_an_error error: type none has no method `replace` ┌─ @local/typewriter-chicago:1.0.0/punctuation.typ:7:13 │ 7 │ let text = text 8 │… | fd48d95 | a5110b6 |
| P1.3 | a second surname can start with an accent in TeX | expected "García Álvarez, Juan. 2001. Aa. Özil, Kim Van, and H. Ørsted." in: Reizen en regels Sam Voorbeeld Word count: 0 (García Álvarez 2001), (Van Özil and Ørsted 2… | fc33073 | 9cb50f1 |
| P1.3 | a formula shows no key and keeps the style of a title | Reizen en regels Sam Voorbeeld Word count: 0 (The 𝑎 2 Rule 2001), (𝑥 or Not? 2002), (Moss 2003), (Moss 2004), (Moss 2005), (The 𝑒 Post 2006). | 0d61aa1 | ac48d74 |
| P1.3 | no dash in a full citation, no second full stop after a name | a_name_that_ends_with_a_full_stop_gets_no_second_one expected "Okely, Judith. 1996. Culture." in: Reizen en regels Sam Voorbeeld Word count: 0 (Okely 1983b) 1 ———. 199… | 97ba9dc | 1067d94 |
| P1.3 | quotation marks of TeX and short years are curly | expected "“‘Such Stuff’ in the ’60s.”" in: Reizen en regels Sam Voorbeeld Word count: 0 (Moss 2001), (Moss 2002), (Moss 2003), (Moss 2004), (J.~Smit 2006) Bibliography… | 6725547 | ac6fb37 |
| P1.3 | 'and others' becomes 'et al.' | expected "(Smith et al. 2001b), (Smith, Kok, et al. 2001), (Smith et al. 2001a), (Smith 2001), (Smith et al. 2001c). (Vos 2001)" in: Reizen en regels Sam Voorbeeld Wor… | 85923b0 | 58bf90a |
| P1.3 | no loose full stop after an article, no suffix in the text | an_article_that_goes_by_its_journal_has_no_loose_full_stop expected "(M. L. King 1967), (A. King 1967), (Davis 1968)" in: Reizen en regels Sam Voorbeeld Word count: 0… | d02433e | 5cd3535 |
| P1.3 | what the generated bibliographies found | an_empty_field_can_have_comments_around_it an_entry_takes_only_what_belongs_to_its_kind_from_another the_same_printed_name_is_the_same_name expected "On Water. 2001."… | b27888b | 3d54596 |
| P1.3 | other roles of editors, and dots and question marks | only_an_editor_with_the_role_of_editor_takes_the_place_of_the_author expected "Wait... 2001." in: Reizen en regels Sam Voorbeeld Word count: 0 (Wait... 2001), (Moss 20… | 43e14d5 | e305b1a |
| P1.3 | a series and a collection give the name that Typst prints | expected "(Studies 2001a), (Studies 2001b), (Raad 2001a), (Raad 2001b)" in: Reizen en regels Sam Voorbeeld Word count: 0 (Studies 2001a), (Studies 2001), (Raad 2001),… | ea49504 | 89802c7 |
| P1.3 | compare what the template reads with what Typst prints | Not red first: 156 entries in a .bib file and 90 in YAML, in both languages: order, years, names, dashes and unique citations. Passes at once, because the faults that… | e211147 | – |
| P1.3 | a work without people goes by its title | a_work_without_people_has_the_place_of_the_name_that_is_printed a_yaml_file_is_read_like_typst_reads_it an_article_does_not_count_when_sorting_newspapers_organisations… | eb05d13 | 837163e |
| P1.3 | ibid. with the author in the sentence, and a year with pages | a_repeated_citation_with_the_name_in_the_sentence_becomes_ibid a_year_keeps_its_pages_and_becomes_ibid_when_repeated expected "Okely zegt (Okely 1983, 1). Okely zegt o… | 1cbf7a2 | dd613ca |
| P1.3 | a year as the source of a quotation gets parentheses | expected "Moss: ‘Een’ (2011, 3). Dan: ‘Twee’ (ibid., 4)." in: Reizen en regels Sam Voorbeeld Aantal woorden: 4 Moss: ‘Een’ 2011, 3. Dan: ‘Twee’ (ibid., 4). Bibliografi… | 1d8674e | 863145d |
| P1.3 | the words in a box count | assertion `left == right` failed left: 2 right: 11 | f079f55 | 4f1ed2f |
| P1.3 | a paragraph after a quotation or illustration is indented | after_a_quotation_another_indent_of_the_writer_is_kept found 72 instead of 108 found 72 instead of 128.69291338582678 | be2a54f | de0de38 |
| P1.3 | indents after frames and images, and with labels and settings | the_indents_keep_labels_and_accept_a_setting_without_text_after_it expected "Woorden in een zin. (groep)" in: Reizen en regels Sam Voorbeeld Aantal woorden: 5 Citaat W… | cafda02 | 2a0e345 |
| P1.3 | the title of an issue is the title of proceedings | assertion `left == right` failed left: ["Boeren.", ".", "Akkers."] right: ["Akkers.", "Boeren.", "Dorpen."] | 0568057 | 678ad60 |
| P1.3 | cover the order of citations around quotations and hidden text | Not red first: Passed at once, mutation checked: a source given as a label, its place after the quotation, layout as text that can't be read, and an invisible citation… | cce4ffd | – |
| P1.3 | an entry in an encyclopedia has its title in quotation marks | expected "(“Water” 2001), (Moss 2001)" in: Reizen en regels Sam Voorbeeld Word count: 0 (Water 2001), (Moss 2001) Bibliography Moss, Kim. 2001. “Water.” In Lexicon. Sage. | 1d33204 | 6a12b96 |
| P1.3 | a name that stands in for an author can be in the sentence | expected "A The Guardian (2016a, 1–3). B The Guardian (ibid., 2). C The Guardian (2016b, 4)." in: Reizen en regels Sam Voorbeeld Word count: 19 A (2016a, 1–3). B (ibid… | 7ad76d4 | 388eb85 |
| P1.3 | articles and theses leave out the publisher and place | articles_and_theses_leave_out_the_publisher_and_place assertion `left == right` failed left: ["Aa, B. 1991. “Culture.” Etnofoor 18. Hoboken: Wiley.", "Bb, B. 1991. “Bi… | 4e742fb | 0d74347 |
| P1.3 | a date comes from the parent but not from the parent of that | expected "(Pot), (Pot 2011)" in: Reizen en regels Sam Voorbeeld Word count: 0 (Pot), (Pot 2011b) Bibliography Pot, An. “Aa.” In Zuid. | ea2e004 | fce99de |
| P1.3 | extra space after a quotation keeps the indent | found 72 instead of 108 | a038cc0 | b82ddce |
| P1.3 | names in a sentence, publishers, organisations and percent signs | Not red first: The broad test now also has the prose and author forms, and a publisher and place on every kind of entry. Passed at once, mutation checked: the fixes fo… | 0ef3476 | – |
| P1.3 | a name in the sentence stays outside the parentheses next to it | expected "A (Moss 2011) The Guardian (2016) (Moss 2011) b." in: Reizen en regels Sam Voorbeeld Word count: 4 A (Moss 2011; The Guardian 2016) (2016) (Moss 2011) b. C (… | b104a1b | 217c017 |
| P1.3 | a citation next to any name in the sentence keeps its parentheses | expected "A Clifford (1997) (Moss 2011) b.", got "A Clifford (1997); Moss 2011 b." | 5bf2032 | ad4ed07 |
| P1.3 | a citation next to only a name keeps its parentheses | expected "A Clifford (Moss 2011) b.", got "A Clifford; Moss 2011 b." | c1ef553 | ad4ed07 |
| P1.3 | an author without a year has no empty parentheses | expected "A Loos b.", got "A Loos () b." | f5d6c03 | ad4ed07 |
| P1.3 | a set rule can put every name in the sentence | error: maximum show rule depth exceeded | d9e2526 | 6caddcd |
| P1.3 | a name in the sentence ignores the form in a set rule | expected "A Clifford (1997) b", got "A 1997 (1997) b" | 538935b | 6caddcd |
| P1.3 | a work cited only inside context can be in the sentence | Not red first: records existing behaviour. Checked by removing the guard: "cannot access fields on type none". | df11ddb | – |
| P1.3 | a name in the sentence takes its pages from a set rule | error: maximum show rule depth exceeded | c18f192 | 2a15c5a |
| P1.3 | a year takes its pages from a set rule | error: maximum show rule depth exceeded | 842e137 | 2a15c5a |
| P1.3 | a year with a letter and pages has one letter | expected "(1983b, 5)", got "(1983b, 5b)" | 5b2e542 | 91c2e04 |
| P1.3 | ibid. works in a list with typed numbers | error: unexpected argument: number | f65e805 | d7ce5ff |
| P1.3 | random series of citations follow the rules | Not red first for *ibid.* itself; it fails without either of the two fixes above. Checked with 12 faults in `ibid.typ`: each made it fail. | f2de3f8, bd630f4 | – |
