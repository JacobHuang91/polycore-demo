//! Node binding (napi-rs), loaded by typescript/native/index.cjs. Converts types and calls the core.

use napi::bindgen_prelude::*;
use napi_derive::napi;

#[napi]
pub fn version() -> String {
    polycore::version().to_string()
}

#[napi]
pub fn mask_phone(value: Option<String>) -> String {
    polycore::mask_phone(value.as_deref())
}

#[napi]
pub fn greet(name: String) -> Result<String> {
    polycore::greet(&name).map_err(|e| Error::new(Status::InvalidArg, e.to_string()))
}
