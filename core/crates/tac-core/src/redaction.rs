//! PII redaction for log output.

use std::sync::LazyLock;

use regex::{Captures, Regex};

/// What a redacted value is replaced with.
pub const MASK: &str = "***";

/// `<Parameter ... value="...">`, either quote style, case-insensitive.
///
/// The SDKs used `(<Parameter\b[^>]*?\bvalue=)(["'])(.*?)\2`. The `regex` crate has
/// no backreferences, so each quote style is spelled out; `[^"\n]*` is what `.*?`
/// followed by the same quote matched there (`.` stops at a line break).
static TWIML_PARAMETER_VALUE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)(<Parameter\b[^>]*?\bvalue=)(?:(")[^"\n]*"|(')[^'\n]*')"#)
        .expect("valid regex")
});

/// Mask `<Parameter value="...">` contents in TwiML, keeping the names.
///
/// `<Parameter>` children carry whatever the developer put in custom parameters
/// (profile IDs, caller names). Names stay, because knowing which parameters were
/// sent is the point of logging the TwiML. Either quote style is handled.
pub fn redact_twiml_parameters(twiml: &str) -> String {
    TWIML_PARAMETER_VALUE
        .replace_all(twiml, |caps: &Captures| {
            let quote = caps
                .get(2)
                .or_else(|| caps.get(3))
                .map_or("", |m| m.as_str());
            format!("{}{quote}{MASK}{quote}", &caps[1])
        })
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Deserialize)]
    struct Case {
        name: String,
        input: String,
        expected: String,
    }

    #[derive(serde::Deserialize)]
    struct Fixtures {
        redact_twiml_parameters: Vec<Case>,
    }

    #[test]
    fn shared_fixtures() {
        let raw = include_str!("../../../fixtures/redaction.json");
        let fixtures: Fixtures = serde_json::from_str(raw).expect("fixtures parse");
        assert!(!fixtures.redact_twiml_parameters.is_empty());
        for case in fixtures.redact_twiml_parameters {
            assert_eq!(
                redact_twiml_parameters(&case.input),
                case.expected,
                "case: {}",
                case.name
            );
        }
    }

    #[test]
    fn empty_input() {
        assert_eq!(redact_twiml_parameters(""), "");
    }
}
