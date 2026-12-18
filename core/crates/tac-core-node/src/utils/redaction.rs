//! `tac_core::utils::redaction`, exposed to the TypeScript SDK as `maskPhone` etc.

use napi_derive::napi;
use tac_core::utils::redaction;

#[napi]
pub fn mask_phone(value: Option<String>) -> String {
    redaction::mask_phone(value.as_deref())
}

#[napi]
pub fn mask_email(value: Option<String>) -> String {
    redaction::mask_email(value.as_deref())
}

#[napi]
pub fn mask_address(value: Option<String>) -> String {
    redaction::mask_address(value.as_deref())
}
