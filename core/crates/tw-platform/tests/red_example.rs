//! Fails on purpose, to show that a failing test gives a red check (R-001).

#[test]
fn fails_on_purpose() {
    assert_eq!(1 + 1, 3);
}
