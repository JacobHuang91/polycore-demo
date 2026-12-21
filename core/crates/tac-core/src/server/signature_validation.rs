//! Rebuilding the URL Twilio signed (`tac.server.signature_validation`).
//!
//! Only the URL rebuild moves here. Each language's Twilio library already
//! computes and compares the HMAC, and reading the request stays with each
//! SDK's web framework, which passes the pieces in.

/// The parts of an incoming request the URL is rebuilt from. Header values
/// are as received (`None` when absent); `path` is the request path and
/// `query` the raw query string without `?`.
#[derive(Debug, Clone, Default)]
pub struct RequestParts<'a> {
    pub forwarded_proto: Option<&'a str>,
    pub forwarded_host: Option<&'a str>,
    pub host: Option<&'a str>,
    /// The scheme the server saw: `http`/`https`, or `ws`/`wss` for a WebSocket.
    pub scheme: &'a str,
    /// The host and port the server saw, used when no host header is present.
    pub netloc: &'a str,
    pub path: &'a str,
    pub query: &'a str,
}

/// The first value of a comma-separated header (one per proxy hop), trimmed.
fn first_hop(header: &str) -> &str {
    header.split(',').next().unwrap_or("").trim()
}

/// A header value, treating an empty one as absent (Python's `a or b`).
fn present(header: Option<&str>) -> Option<&str> {
    header.filter(|h| !h.is_empty())
}

/// The URL Twilio signed for an HTTP webhook: X-Forwarded-Proto (else the
/// request's scheme), X-Forwarded-Host (else Host, else the server's host),
/// then the path and the query.
pub fn webhook_url(parts: &RequestParts<'_>) -> String {
    let proto = first_hop(present(parts.forwarded_proto).unwrap_or(parts.scheme));
    let host = first_hop(
        present(parts.forwarded_host)
            .or(present(parts.host))
            .unwrap_or(parts.netloc),
    );
    let mut url = format!("{proto}://{host}{}", parts.path);
    if !parts.query.is_empty() {
        url.push('?');
        url.push_str(parts.query);
    }
    url
}

/// The host Twilio connected to, from X-Forwarded-Host or Host; empty if
/// neither is set. A WebSocket without one is refused.
pub fn websocket_host(forwarded_host: Option<&str>, host: Option<&str>) -> String {
    first_hop(present(forwarded_host).or(present(host)).unwrap_or("")).to_string()
}

/// The scheme and host Twilio connected to. X-Forwarded-Proto reports the
/// HTTP scheme of the upgrade, so `https` becomes `wss` and `http` `ws`.
fn websocket_origin(parts: &RequestParts<'_>) -> String {
    let proto = match present(parts.forwarded_proto) {
        Some(header) => match first_hop(header) {
            "https" => "wss".to_string(),
            "http" => "ws".to_string(),
            other => other.to_string(),
        },
        None => parts.scheme.to_string(),
    };
    let host = websocket_host(parts.forwarded_host, parts.host);
    let host = if host.is_empty() {
        parts.netloc.to_string()
    } else {
        host
    };
    format!("{proto}://{host}")
}

/// The URL and params Twilio signed for a WebSocket upgrade. The query is
/// signed as params, not as part of the URL: each name's first non-empty
/// value, decoded as a form (`+` is a space).
pub fn websocket_url_and_params(parts: &RequestParts<'_>) -> (String, Vec<(String, String)>) {
    let url = format!("{}{}", websocket_origin(parts), parts.path);
    (url, parse_query_first(parts.query))
}

/// The WebSocket URL with its path and query exactly as sent, for a
/// signature over the full URL. `parts.path` must be the raw path here.
pub fn raw_websocket_url(parts: &RequestParts<'_>) -> String {
    let url = format!("{}{}", websocket_origin(parts), parts.path);
    if parts.query.is_empty() {
        url
    } else {
        format!("{url}?{}", parts.query)
    }
}

/// Python's `{k: v[0] for k, v in parse_qs(query).items()}`.
fn parse_query_first(query: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for pair in query.split('&') {
        let Some((name, value)) = pair.split_once('=') else {
            continue; // no '=': parse_qs drops it
        };
        if value.is_empty() {
            continue; // blank values are dropped
        }
        let name = form_decode(name);
        if out.iter().any(|(k, _)| *k == name) {
            continue;
        }
        out.push((name, form_decode(value)));
    }
    out
}

/// `urllib.parse.unquote_plus`: `+` is a space, `%XX` a byte, and bytes that
/// aren't UTF-8 become U+FFFD.
fn form_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => match (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                (Some(h), Some(l)) => {
                    out.push(h * 16 + l);
                    i += 2;
                }
                _ => out.push(b'%'),
            },
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex(b: u8) -> Option<u8> {
    (b as char).to_digit(16).map(|d| d as u8)
}
