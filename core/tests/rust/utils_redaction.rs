//! Runs core/tests/fixtures/utils/redaction.json against the Rust core.

use tac_core::utils::redaction::{mask_address, mask_email, mask_phone};

#[derive(serde::Deserialize)]
struct Case {
    #[serde(rename = "fn")]
    function: String,
    input: Option<String>,
    expected: String,
}

#[test]
fn fixtures() {
    let raw = include_str!("../fixtures/utils/redaction.json");
    let cases: Vec<Case> = serde_json::from_str(raw).expect("fixtures parse");
    assert!(!cases.is_empty());
    for case in cases {
        let input = case.input.as_deref();
        let actual = match case.function.as_str() {
            "mask_phone" => mask_phone(input),
            "mask_email" => mask_email(input),
            "mask_address" => mask_address(input),
            other => panic!("unknown fn {other}"),
        };
        assert_eq!(actual, case.expected, "{}({:?})", case.function, case.input);
    }
}
