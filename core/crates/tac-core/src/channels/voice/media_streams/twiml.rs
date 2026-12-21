//! The Media Streams TwiML emitter
//! (`tac.channels.voice.media_streams.twiml.generate_twiml`): `<Connect><Stream>`.
//!
//! As with ConversationRelay, the SDK merges the option layers and passes the
//! result in as JSON with Python's field names.

use crate::channels::voice::twiml::{
    add_parameters, parse_options, resolve_websocket_url, truthy, Element, TwimlError,
};

/// Generates the TwiML that connects a call to a bidirectional Media Stream.
pub fn generate_twiml(
    websocket_url: Option<&str>,
    options_json: Option<&str>,
) -> Result<String, TwimlError> {
    let options = parse_options(options_json)?;
    let url = resolve_websocket_url(websocket_url, &options)?;

    let mut connect = Element::new("Connect");
    for (option, attr) in [("action_url", "action"), ("action_method", "method")] {
        if truthy(options.get(option)) {
            connect.set(attr, &options[option]);
        }
    }

    let mut stream = Element::new("Stream");
    stream.set_str("url", &url);
    for attr in ["name", "status_callback", "status_callback_method"] {
        if truthy(options.get(attr)) {
            stream.set(attr, &options[attr]);
        }
    }
    add_parameters(&mut stream, options.get("custom_parameters"));

    connect.child(stream);
    let mut response = Element::new("Response");
    response.child(connect);
    Ok(response.to_document())
}
