//! The TwiML writer the voice providers share (`tac.channels.voice.twiml`).
//!
//! The Python SDK builds TwiML with the Twilio library, which serializes with
//! `xml.etree.ElementTree`. This writes the same bytes: attributes sorted by
//! name, `" />"` on empty elements, and ElementTree's attribute escaping.

use serde_json::{Map, Value};

use crate::utils::pyfmt::py_str;

const XML_DECLARATION: &str = r#"<?xml version="1.0" encoding="UTF-8"?>"#;

/// Raised when neither the argument nor the options give a WebSocket URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TwimlError {
    /// No WebSocket URL, or only whitespace.
    MissingWebsocketUrl,
    /// The options are not a JSON object.
    InvalidOptions(String),
}

impl std::fmt::Display for TwimlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TwimlError::MissingWebsocketUrl => f.write_str(
                "generate_twiml requires a WebSocket URL — pass it positionally or \
                 set options.websocket_url.",
            ),
            TwimlError::InvalidOptions(why) => write!(f, "invalid TwiML options: {why}"),
        }
    }
}

impl std::error::Error for TwimlError {}

/// One TwiML element. Attribute values are already text.
#[derive(Debug, Default)]
pub(crate) struct Element {
    name: &'static str,
    attrs: Vec<(String, String)>,
    children: Vec<Element>,
}

impl Element {
    pub(crate) fn new(name: &'static str) -> Self {
        Element {
            name,
            ..Default::default()
        }
    }

    /// Sets an attribute the way the Twilio library's `TwiML(**kwargs)` does:
    /// the keyword goes through `lower_camel`, `None` is skipped, a later value
    /// for the same name replaces the earlier one, and bools are `true`/`false`.
    pub(crate) fn set(&mut self, keyword: &str, value: &Value) {
        let Some(text) = attr_text(value) else {
            return;
        };
        let name = lower_camel(twiml_keyword(keyword));
        if let Some(slot) = self.attrs.iter_mut().find(|(k, _)| *k == name) {
            slot.1 = text;
        } else {
            self.attrs.push((name, text));
        }
    }

    pub(crate) fn set_str(&mut self, keyword: &str, value: &str) {
        self.set(keyword, &Value::String(value.to_string()));
    }

    pub(crate) fn child(&mut self, element: Element) -> &mut Element {
        self.children.push(element);
        self.children.last_mut().expect("just pushed")
    }

    /// The whole document: XML declaration, then this element.
    pub(crate) fn to_document(&self) -> String {
        let mut out = String::from(XML_DECLARATION);
        self.write(&mut out);
        out
    }

    fn write(&self, out: &mut String) {
        out.push('<');
        out.push_str(self.name);
        let mut attrs: Vec<&(String, String)> = self.attrs.iter().collect();
        attrs.sort_by(|a, b| a.0.cmp(&b.0));
        for (k, v) in attrs {
            out.push(' ');
            out.push_str(k);
            out.push_str("=\"");
            escape_attr(v, out);
            out.push('"');
        }
        if self.children.is_empty() {
            out.push_str(" />");
            return;
        }
        out.push('>');
        for child in &self.children {
            child.write(out);
        }
        out.push_str("</");
        out.push_str(self.name);
        out.push('>');
    }
}

/// The text of an attribute value, or `None` to leave the attribute out.
fn attr_text(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::Bool(b) => Some(b.to_string()),
        other => Some(py_str(other)),
    }
}

/// The Twilio library's `TwiML.MAP`: keywords that are Python reserved words.
fn twiml_keyword(keyword: &str) -> &str {
    match keyword {
        "from_" => "from",
        "xml_lang" => "xml:lang",
        "interpret_as" => "interpret-as",
        "for_" => "for",
        "break_" => "break",
        other => other,
    }
}

/// The Twilio library's `lower_camel`: `speech_model` → `speechModel`. A name
/// without `_` is left alone, so camelCase names pass through.
pub(crate) fn lower_camel(name: &str) -> String {
    if name.is_empty() || !name.contains('_') {
        return name.to_string();
    }
    let titled: String = name.split('_').map(py_title).collect();
    let mut chars = titled.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// Python's `str.title()`: each run of letters starts upper case, the rest lower.
fn py_title(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    let mut after_letter = false;
    for c in word.chars() {
        if c.is_alphabetic() {
            if after_letter {
                out.extend(c.to_lowercase());
            } else {
                out.extend(c.to_uppercase());
            }
            after_letter = true;
        } else {
            out.push(c);
            after_letter = false;
        }
    }
    out
}

/// ElementTree's `_escape_attrib`.
fn escape_attr(value: &str, out: &mut String) {
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\r' => out.push_str("&#13;"),
            '\n' => out.push_str("&#10;"),
            '\t' => out.push_str("&#09;"),
            c => out.push(c),
        }
    }
}

/// Parses the options JSON. Missing or `null` means no options.
pub(crate) fn parse_options(options_json: Option<&str>) -> Result<Map<String, Value>, TwimlError> {
    let Some(raw) = options_json else {
        return Ok(Map::new());
    };
    match serde_json::from_str::<Value>(raw) {
        Ok(Value::Object(map)) => Ok(map),
        Ok(Value::Null) => Ok(Map::new()),
        Ok(other) => Err(TwimlError::InvalidOptions(format!(
            "expected an object, got {other}"
        ))),
        Err(e) => Err(TwimlError::InvalidOptions(e.to_string())),
    }
}

/// The WebSocket URL: the argument when given, else `options.websocket_url`.
/// Empty or whitespace-only is an error.
pub(crate) fn resolve_websocket_url(
    websocket_url: Option<&str>,
    options: &Map<String, Value>,
) -> Result<String, TwimlError> {
    let resolved = match websocket_url {
        Some(url) => Some(url.to_string()),
        None => options
            .get("websocket_url")
            .and_then(Value::as_str)
            .map(str::to_string),
    };
    match resolved {
        Some(url) if !url.trim().is_empty() => Ok(url),
        _ => Err(TwimlError::MissingWebsocketUrl),
    }
}

/// Python truthiness for an option value: `None`, `""`, `0`, `False`, `[]`
/// and `{}` are false.
pub(crate) fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
    }
}

/// Adds a `<Parameter name value>` child for each custom parameter that isn't
/// `None`, with the value as Python's `str(value)`.
pub(crate) fn add_parameters(parent: &mut Element, params: Option<&Value>) {
    let Some(Value::Object(params)) = params else {
        return;
    };
    for (name, value) in params {
        if value.is_null() {
            continue;
        }
        let mut param = Element::new("Parameter");
        param.set_str("name", name);
        param.set_str("value", &py_str(value));
        parent.child(param);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lower_camel_matches_twilio() {
        assert_eq!(lower_camel("speech_model"), "speechModel");
        assert_eq!(lower_camel("welcomeGreeting"), "welcomeGreeting");
        assert_eq!(lower_camel("foo_BAR"), "fooBar");
        assert_eq!(lower_camel("tts2go_x"), "tts2GoX");
        assert_eq!(lower_camel("url"), "url");
    }
}
