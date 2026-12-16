//! Runs the shared fixtures in core/tests/fixtures, the same files the Python and Node tests run.

use serde::Deserialize;

#[derive(Deserialize)]
struct Case {
    input: Option<String>,
    expected: String,
}

#[test]
fn mask_phone_fixtures() {
    let text = include_str!("../../../tests/fixtures/mask_phone.json");
    let cases: Vec<Case> = serde_json::from_str(text).unwrap();
    assert!(!cases.is_empty());
    for case in cases {
        assert_eq!(polycore::mask_phone(case.input.as_deref()), case.expected, "input {:?}", case.input);
    }
}

#[test]
fn greet_rejects_blank_name() {
    assert_eq!(polycore::greet("  "), Err(polycore::CoreError::EmptyName));
    assert!(polycore::greet("Ada").unwrap().starts_with("Hello, Ada!"));
}
