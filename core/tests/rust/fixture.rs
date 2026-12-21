//! Shared by the fixture tests: loads core/tests/fixtures/<path>.json. Each
//! test uses only some of these helpers.
#![allow(dead_code)]

use serde_json::Value;

pub fn load(path: &str) -> Vec<Value> {
    let file = format!("{}/../../tests/fixtures/{path}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{file}: {e}"));
    let cases: Vec<Value> = serde_json::from_str(&raw).expect("fixtures parse");
    assert!(!cases.is_empty(), "{path} has no cases");
    cases
}

pub fn opt_str(v: &Value) -> Option<&str> {
    v.as_str()
}

pub fn options_json(case: &Value) -> Option<String> {
    match &case["options"] {
        Value::Null => None,
        other => Some(other.to_string()),
    }
}

pub fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| a.iter().map(|s| s.as_str().unwrap().to_string()).collect())
        .unwrap_or_default()
}
