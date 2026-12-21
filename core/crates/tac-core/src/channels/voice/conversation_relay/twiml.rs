//! The ConversationRelay TwiML emitter
//! (`tac.channels.voice.conversation_relay.twiml.generate_twiml`).
//!
//! Only the XML moves here. Layering the option sources (TAC defaults, host,
//! channel defaults, per-call) stays in each SDK, which passes the merged
//! options in as JSON with Python's field names (`welcome_greeting`, ...).

use serde_json::{Map, Value};

use crate::channels::voice::twiml::{
    add_parameters, parse_options, resolve_websocket_url, truthy, Element, TwimlError,
};

/// Options that become `<ConversationRelay>` attributes, in Python's order.
/// Every other option (`websocket_url`, `action_url`, `languages`,
/// `custom_parameters`, `extra`) is handled on its own.
pub const RELAY_ATTRS: &[&str] = &[
    "welcome_greeting",
    "welcome_greeting_interruptible",
    "conversation_configuration",
    "conversation_id",
    // language / TTS / STT
    "language",
    "tts_language",
    "transcription_language",
    "voice",
    "tts_provider",
    "transcription_provider",
    "speech_model",
    "elevenlabs_text_normalization",
    // turn detection / interruption
    "eot_threshold",
    "partial_prompts",
    "deepgram_smart_format",
    "speech_timeout",
    "interruptible",
    "interrupt_sensitivity",
    "report_input_during_agent_speech",
    "ignore_backchannel",
    "preemptible",
    "dtmf_detection",
    // hints / events / debug / intelligence
    "hints",
    "events",
    "debug",
    "intelligence_service",
];

/// `<Language>` attributes besides `code`.
const LANGUAGE_ATTRS: &[&str] = &[
    "voice",
    "tts_provider",
    "transcription_provider",
    "speech_model",
];

/// Generates the TwiML that connects a call to ConversationRelay.
///
/// `websocket_url` wins over `options.websocket_url`. When
/// `options.conversation_id` is set, `conversation_configuration` is left
/// out: ConversationRelay ignores the ID when both are present. An empty
/// `conversation_id` counts as unset.
pub fn generate_twiml(
    websocket_url: Option<&str>,
    options_json: Option<&str>,
) -> Result<String, TwimlError> {
    let options = parse_options(options_json)?;
    let url = resolve_websocket_url(websocket_url, &options)?;
    Ok(build(&url, &options).to_document())
}

fn build(url: &str, options: &Map<String, Value>) -> Element {
    let mut response = Element::new("Response");

    let mut connect = Element::new("Connect");
    if truthy(options.get("action_url")) {
        connect.set("action", &options["action_url"]);
    }

    // Python builds one kwargs dict (url, typed attributes, then `extra`
    // merged over them) and hands it to the Twilio library, which drops
    // None values. Mirror both steps so `extra` replaces exactly as there.
    let mut kwargs: Map<String, Value> = Map::new();
    kwargs.insert("url".into(), Value::String(url.to_string()));
    let has_conversation_id = truthy(options.get("conversation_id"));
    for &attr in RELAY_ATTRS {
        let Some(value) = options.get(attr) else {
            continue;
        };
        if value.is_null()
            || (attr == "conversation_configuration" && has_conversation_id)
            || (attr == "conversation_id" && !truthy(Some(value)))
        {
            continue;
        }
        // `interruptible` also takes a bool; emit the documented enum.
        let value = match (attr, value) {
            ("interruptible", Value::Bool(b)) => {
                Value::String(if *b { "any" } else { "none" }.into())
            }
            _ => value.clone(),
        };
        kwargs.insert(attr.to_string(), value);
    }
    if let Some(Value::Object(extra)) = options.get("extra") {
        for (k, v) in extra {
            kwargs.insert(k.clone(), v.clone());
        }
    }

    let mut relay = Element::new("ConversationRelay");
    for (k, v) in &kwargs {
        relay.set(k, v);
    }

    if let Some(Value::Array(languages)) = options.get("languages") {
        for lang in languages {
            let mut element = Element::new("Language");
            if let Some(code) = lang.get("code") {
                element.set("code", code);
            }
            for &attr in LANGUAGE_ATTRS {
                if let Some(value) = lang.get(attr) {
                    element.set(attr, value);
                }
            }
            relay.child(element);
        }
    }

    add_parameters(&mut relay, options.get("custom_parameters"));

    connect.child(relay);
    response.child(connect);
    response
}
