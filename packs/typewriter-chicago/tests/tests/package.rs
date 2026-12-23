//! The package itself: manifest, variants, starter documents and errors
//! (R-002 and P1.3).

use typewriter_chicago_tests::{Pdf, Project, pack};

#[test]
fn the_manifest_describes_the_package_and_its_variants() {
    let manifest = std::fs::read_to_string(pack().join("typst.toml")).unwrap_or_default();
    let project = Project::new().file("typst.toml", &manifest);

    let result = project.try_compile(
        r#"
        #let manifest = toml("typst.toml")
        #assert.eq(manifest.package.name, "typewriter-chicago")
        #assert.eq(manifest.package.version, "1.0.0")
        #assert.eq(manifest.template, (path: "template", entrypoint: "short-essay.typ"))
        #let tool = manifest.tool.typewriter
        #assert.eq(tool.schema, 1)
        #assert.eq(tool.variants, (
          (
            id: "short-essay",
            name: (en: "Short essay", nl: "Kort essay"),
            template: "template/short-essay.typ",
            word-limit: 3000,
          ),
          (
            id: "thesis",
            name: (en: "Thesis", nl: "Lang werkstuk"),
            template: "template/thesis.typ",
            word-limit: 12000,
          ),
        ))
        #assert.eq(tool.fonts, (
          (family: "Times New Roman", fallbacks: ("TeX Gyre Termes", "Liberation Serif")),
        ))
        #assert.eq(tool.wordcount, (
          headings: true, bibliography: false, front-page: false, citations: false,
        ))
        "#,
    );

    assert!(result.is_ok(), "{}", result.unwrap_err());
}

/// The error of a document that calls the template with `arguments`.
fn error_with(arguments: &str) -> String {
    let document = format!(
        "#import \"@local/typewriter-chicago:1.0.0\": chicago\n\
         #show: chicago.with({arguments})\nText"
    );
    Project::new()
        .try_compile(&document)
        .expect_err("the document should not compile")
}

#[test]
fn an_unknown_variant_is_an_error() {
    let error = error_with(r#"variant: "poem", title: "T", author: "A""#);

    assert!(
        error.contains(r#"unknown variant "poem": use "short-essay" or "thesis""#),
        "{error}"
    );
}

#[test]
fn a_missing_title_is_an_error() {
    let error = error_with(r#"author: "A""#);

    assert!(error.contains("the title is missing"), "{error}");
}

#[test]
fn a_missing_author_is_an_error() {
    let error = error_with(r#"title: "T""#);

    assert!(error.contains("the author is missing"), "{error}");
}

#[test]
fn an_empty_title_or_author_is_missing_too() {
    for empty in [r#""""#, "[]"] {
        let error = error_with(&format!(r#"title: {empty}, author: "A""#));
        assert!(error.contains("the title is missing"), "{empty}: {error}");

        let error = error_with(&format!(r#"title: "T", author: {empty}"#));
        assert!(error.contains("the author is missing"), "{empty}: {error}");
    }
}

#[test]
fn a_misspelled_argument_is_an_error() {
    let error = error_with(r#"title: "T", author: "A", subtitel: "S""#);

    assert!(error.contains("unexpected argument: subtitel"), "{error}");
}

/// Starts a project with `typst init`, as a user would.
fn init() -> Project {
    let project = Project::new();
    let output = project.typst(&["init", "@local/typewriter-chicago:1.0.0", "essay"]);
    let messages = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{messages}");
    project
}

/// Compiles a starter document, which may give no warnings.
fn compile_starter(name: &str) -> Pdf {
    let project = init();
    let document = std::fs::read_to_string(project.path().join("essay").join(name)).unwrap();
    std::fs::copy(
        project.path().join("essay/references.bib"),
        project.path().join("references.bib"),
    )
    .unwrap();
    match project.try_compile(&document) {
        Ok(path) => Pdf::read(&path),
        Err(error) => panic!("{error}"),
    }
}

#[test]
fn the_starter_document_of_an_essay_compiles() {
    let pdf = compile_starter("short-essay.typ");

    pdf.assert_contains("Titel van je essay");
    pdf.assert_contains("Bibliografie");
    assert!(!pdf.contains("Inhoudsopgave"));
}

#[test]
fn the_starter_document_of_a_thesis_compiles() {
    let pdf = compile_starter("thesis.typ");

    pdf.assert_contains("Titel van je scriptie");
    pdf.assert_contains("Geraadpleegd op 28 februari 2010. doi:10.1086/599247.");
    pdf.assert_contains("Inhoudsopgave");
    pdf.assert_contains("Bibliografie");
}

#[test]
fn a_bibliography_by_file_name_is_an_error() {
    let error = Project::new()
        .file("references.bib", "@book{moss, title = {Water}}")
        .try_compile(
            "#import \"@local/typewriter-chicago:1.0.0\": chicago\n\
             #show: chicago.with(title: [T], author: [A])\n\
             @moss #bibliography(\"references.bib\")",
        )
        .expect_err("the document should not compile");

    let advice = r#"use bibliography(read("references.bib", encoding: none))"#;
    assert!(error.contains(advice), "{error}");
}

/// The error for a document that cites `@a` from a file with `entries`.
fn error_for(entries: &str) -> String {
    Project::new()
        .file("references.bib", entries)
        .try_compile(
            "#import \"@local/typewriter-chicago:1.0.0\": *\n\
             #show: chicago.with(title: [Reizen], author: [Sam])\n\
             @a\n#bibliography(read(\"references.bib\", encoding: none))",
        )
        .unwrap_err()
}

#[test]
fn an_entry_that_the_template_cannot_read_is_an_error() {
    // Typst accepts a quotation mark as the first brace of an entry
    let error = error_for("@book\"a, author = {Moss, Kim}, title = {Water}}");

    assert!(
        error.contains("can't read this entry in the bibliography file: @book\"a, author"),
        "{error}"
    );
}

#[test]
fn an_entry_without_a_name_or_title_is_an_error() {
    let error = error_for("@book{a, author = {}, title = {}, date = {2001}}");

    assert!(
        error.contains("the entry a in the bibliography file has no author, editor or title"),
        "{error}"
    );
}

#[test]
fn an_empty_name_among_others_is_an_error() {
    let error = error_for("@book{a, author = {Moss, Kim and {}}, title = {Water}, date = {2001}}");

    assert!(
        error.contains("the entry a in the bibliography file has an empty name"),
        "{error}"
    );
}
