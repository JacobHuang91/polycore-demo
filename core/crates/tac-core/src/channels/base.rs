//! Outbound sender selection (`tac.channels.base.BaseChannel._resolve_outbound_from`).

use serde_json::Value;

use crate::utils::pyfmt::py_repr;

/// Why no sender could be chosen. The Python SDK raises `ValueError` for
/// `NotConfigured` and `RuntimeError` for `NoDefault`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SenderError {
    /// The requested sender is not one of the channel's configured senders.
    NotConfigured(String),
    /// No sender was requested and the channel has no default.
    NoDefault(String),
}

impl SenderError {
    pub fn message(&self) -> &str {
        match self {
            SenderError::NotConfigured(m) | SenderError::NoDefault(m) => m,
        }
    }
}

impl std::fmt::Display for SenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for SenderError {}

/// Picks the outbound From address: `requested` when it is one of the
/// `allowlist` senders (an error otherwise), else the channel `default`.
/// `channel` is the lowercase channel label used in the error (`sms`).
pub fn resolve_outbound_from(
    requested: Option<&str>,
    allowlist: &[String],
    default: Option<&str>,
    channel: &str,
) -> Result<String, SenderError> {
    if let Some(requested) = requested {
        if !allowlist.iter().any(|s| s == requested) {
            let senders = Value::Array(allowlist.iter().cloned().map(Value::String).collect());
            return Err(SenderError::NotConfigured(format!(
                "from_ '{requested}' is not a configured {channel} sender; configured senders: {}",
                py_repr(&senders)
            )));
        }
        return Ok(requested.to_string());
    }
    match default {
        Some(default) => Ok(default.to_string()),
        None => Err(SenderError::NoDefault(format!(
            "No default sender configured for {channel}."
        ))),
    }
}
