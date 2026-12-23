//! The ConversationRelay and Media Streams TwiML emitters
//! (`tac_core::channels::voice::{conversation_relay,media_streams}::twiml`),
//! exposed as `conversation_relay_twiml` and `media_streams_twiml`.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use tac_core::channels::voice::{conversation_relay, media_streams};

/// `options_json` is the merged options as JSON, with Python's field names.
#[pyfunction]
#[pyo3(signature = (websocket_url=None, options_json=None))]
fn conversation_relay_twiml(
    websocket_url: Option<&str>,
    options_json: Option<&str>,
) -> PyResult<String> {
    conversation_relay::twiml::generate_twiml(websocket_url, options_json)
        .map_err(|e| PyValueError::new_err(e.to_string()))
}

#[pyfunction]
#[pyo3(signature = (websocket_url=None, options_json=None))]
fn media_streams_twiml(
    websocket_url: Option<&str>,
    options_json: Option<&str>,
) -> PyResult<String> {
    media_streams::twiml::generate_twiml(websocket_url, options_json)
        .map_err(|e| PyValueError::new_err(e.to_string()))
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // The options the core emits as <ConversationRelay> attributes, so the SDK
    // can check its options model against them.
    m.add(
        "CONVERSATION_RELAY_ATTRS",
        conversation_relay::twiml::RELAY_ATTRS.to_vec(),
    )?;
    m.add_function(wrap_pyfunction!(conversation_relay_twiml, m)?)?;
    m.add_function(wrap_pyfunction!(media_streams_twiml, m)?)?;
    Ok(())
}
