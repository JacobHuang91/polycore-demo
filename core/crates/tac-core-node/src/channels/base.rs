//! `tac_core::channels::base`, exposed as `resolveOutboundFrom`.

use napi::{Error, Result};
use napi_derive::napi;
use tac_core::channels::base;

#[napi]
pub fn resolve_outbound_from(
    requested: Option<String>,
    allowlist: Vec<String>,
    default_sender: Option<String>,
    channel: String,
) -> Result<String> {
    base::resolve_outbound_from(
        requested.as_deref(),
        &allowlist,
        default_sender.as_deref(),
        &channel,
    )
    .map_err(|e| Error::from_reason(e.to_string()))
}
