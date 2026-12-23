//! Runs the ConversationRelay and Media Streams TwiML fixtures against the Rust core.

mod fixture;

use tac_core::channels::voice::{conversation_relay, media_streams, twiml::TwimlError};

type Generate = fn(Option<&str>, Option<&str>) -> Result<String, TwimlError>;

fn run(path: &str, generate: Generate) {
    for case in fixture::load(path) {
        let options = fixture::options_json(&case);
        let actual = generate(fixture::opt_str(&case["websocket_url"]), options.as_deref());
        let name = &case["name"];
        match (&case["expected"], &case["error"]) {
            (expected, serde_json::Value::Null) => {
                assert_eq!(
                    actual.unwrap(),
                    expected.as_str().unwrap(),
                    "{path}: {name}"
                )
            }
            (_, error) => {
                assert_eq!(
                    actual.unwrap_err().to_string(),
                    error.as_str().unwrap(),
                    "{path}: {name}"
                )
            }
        }
    }
}

#[test]
fn conversation_relay() {
    run(
        "channels/voice/conversation_relay/twiml.json",
        conversation_relay::twiml::generate_twiml,
    );
}

#[test]
fn media_streams() {
    run(
        "channels/voice/media_streams/twiml.json",
        media_streams::twiml::generate_twiml,
    );
}
