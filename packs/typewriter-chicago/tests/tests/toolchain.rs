//! The pack is made for one Typst version, so the tests must use that one (R-002).

use typewriter_chicago_tests::typst;

#[test]
fn the_typst_cli_is_version_0_15_1() {
    let output = typst().arg("--version").output().unwrap();

    let version = String::from_utf8(output.stdout).unwrap();
    assert!(version.starts_with("typst 0.15.1"), "found {version:?}");
}
