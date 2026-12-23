//! `tac_core::channels::voice::provider`, exposed as `isUnconfiguredDialedNumber`.

use napi_derive::napi;
use tac_core::channels::voice::provider;

#[napi]
pub fn is_unconfigured_dialed_number(dialed: Option<String>, phone_numbers: Vec<String>) -> bool {
    provider::is_unconfigured_dialed_number(dialed.as_deref(), &phone_numbers)
}
