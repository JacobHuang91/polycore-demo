//! The ConversationRelay and Media Streams TwiML emitters, exposed as
//! `conversationRelayTwiml` and `mediaStreamsTwiml`. `optionsJson` uses the
//! Python SDK's field names (`welcome_greeting`); the TypeScript SDK maps them.

use napi::{Error, Result};
use napi_derive::napi;
use tac_core::channels::voice::{conversation_relay, media_streams};

#[napi]
pub fn conversation_relay_twiml(
    websocket_url: Option<String>,
    options_json: Option<String>,
) -> Result<String> {
    conversation_relay::twiml::generate_twiml(websocket_url.as_deref(), options_json.as_deref())
        .map_err(|e| Error::from_reason(e.to_string()))
}

#[napi]
pub fn media_streams_twiml(
    websocket_url: Option<String>,
    options_json: Option<String>,
) -> Result<String> {
    media_streams::twiml::generate_twiml(websocket_url.as_deref(), options_json.as_deref())
        .map_err(|e| Error::from_reason(e.to_string()))
}
