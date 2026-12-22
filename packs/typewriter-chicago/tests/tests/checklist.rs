//! Keeps `docs/chicago-conformance-checklist.md` complete (P1.3).

use std::fs;

use typewriter_chicago_tests::pack;

#[test]
fn every_item_names_an_existing_test_a_manual_check_or_a_deviation() {
    let path = pack().join("../../docs/chicago-conformance-checklist.md");
    let checklist = fs::read_to_string(path).unwrap();
    // The rows look like: | T-01 | Question? | `layout::test` |
    let rows = checklist
        .lines()
        .filter(|line| line.as_bytes().get(3) == Some(&b'-'));
    let rows: Vec<_> = rows.filter(|line| line.starts_with("| ")).collect();
    assert!(rows.len() > 60, "only {} items", rows.len());

    for row in rows {
        let checked_by = row.trim_end_matches('|').rsplit('|').next().unwrap();
        let mut tests = checked_by
            .split('`')
            .filter(|text| text.contains("::"))
            .peekable();
        let by_hand = checked_by.contains("Manual: ") || checked_by.contains("Deviation ");
        assert!(by_hand || tests.peek().is_some(), "not checked: {row}");
        for test in tests {
            let (file, name) = test.split_once("::").unwrap();
            let code = fs::read_to_string(pack().join(format!("tests/tests/{file}.rs")));
            let exists = code
                .unwrap_or_default()
                .contains(&format!("#[test]\nfn {name}()"));
            assert!(exists, "no test {test}: {row}");
        }
    }
}
