//! The package itself: manifest, variants, starter documents and errors
//! (R-002 and P1.3).

use typewriter_chicago_tests::{Project, pack};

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
fn a_misspelled_argument_is_an_error() {
    let error = error_with(r#"title: "T", author: "A", subtitel: "S""#);

    assert!(error.contains("unexpected argument: subtitel"), "{error}");
}
