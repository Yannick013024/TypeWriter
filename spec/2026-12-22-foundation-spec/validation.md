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
6. Follow the pack's README to make a short essay and a thesis with the Typst CLI. Open both PDFs next to the reference guide and go through `docs/chicago-conformance-checklist.md`.
7. Check in those PDFs that the font is Times New Roman (Preview: Tools → Show Inspector, or compare it with a Word document).
8. Check five references in the PDF against the examples in the guide.

## Security

- [ ] Permissions: the app has no users or server. The CI workflow can only read the repository
- [ ] GitHub rules only became stricter, and the programmer approved the change
- [ ] Input from users and external systems is validated: `settings.toml` and the pack's fields
- [ ] No secrets in code, logs or git
- [ ] Personal data: example documents use made-up names and student numbers
- [ ] The reference guide itself is not in the repository
- [ ] Fonts and other files from outside have their licence next to them

## Ready to merge when

- [ ] Every MUST and MUST NOT has a passing test
- [ ] Every SHOULD and SHOULD NOT is met, or the deviation is explained
- [ ] The full test suite passes
- [ ] The automated test run on the pull request is green
- [ ] The review has no blocking findings
- [ ] The programmer chose the logo and approved the brand colour
- [ ] Every checklist item is linked to a check or listed as a known deviation
- [ ] The programmer did the manual checks

## Results

Filled in by yannick-implementation
