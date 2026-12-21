//! Runs the sender fixtures (channels/base.json, channels/voice/provider.json)
//! against the Rust core.

mod fixture;

use tac_core::channels::base::{resolve_outbound_from, SenderError};
use tac_core::channels::voice::provider::is_unconfigured_dialed_number;

#[test]
fn resolve_outbound_from_fixtures() {
    for case in fixture::load("channels/base.json") {
        let actual = resolve_outbound_from(
            fixture::opt_str(&case["requested"]),
            &fixture::strings(&case["allowlist"]),
            fixture::opt_str(&case["default"]),
            case["channel"].as_str().unwrap(),
        );
        let name = &case["name"];
        if case["error"].is_null() {
            assert_eq!(
                actual.unwrap(),
                case["expected"].as_str().unwrap(),
                "{name}"
            );
        } else {
            let err = actual.unwrap_err();
            let kind = match err {
                SenderError::NotConfigured(_) => "ValueError",
                SenderError::NoDefault(_) => "RuntimeError",
            };
            assert_eq!(kind, case["error"]["type"].as_str().unwrap(), "{name}");
            assert_eq!(
                err.message(),
                case["error"]["message"].as_str().unwrap(),
                "{name}"
            );
        }
    }
}

#[test]
fn is_unconfigured_dialed_number_fixtures() {
    for case in fixture::load("channels/voice/provider.json") {
        let actual = is_unconfigured_dialed_number(
            fixture::opt_str(&case["dialed"]),
            &fixture::strings(&case["phone_numbers"]),
        );
        assert_eq!(
            actual,
            case["expected"].as_bool().unwrap(),
            "{:?}",
            case["dialed"]
        );
    }
}
