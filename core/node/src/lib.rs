//! Node binding of `tac-core`. napi-rs generates `index.js` (which loads the
//! right platform package) and `index.d.ts` from this file.

use napi_derive::napi;

/// What a redacted value is replaced with.
#[napi]
pub const MASK: &str = tac_core::redaction::MASK;

/// Mask `<Parameter value="...">` contents in TwiML, keeping the names.
#[napi]
pub fn redact_twiml_parameters(twiml: String) -> String {
    tac_core::redaction::redact_twiml_parameters(&twiml)
}
