//! `tac_core::server::signature_validation`, exposed as `webhookUrl`,
//! `websocketUrlAndParams`, `rawWebsocketUrl` and `websocketHost`.

use napi_derive::napi;
use tac_core::server::signature_validation::{self as sv};

/// The parts of a request the URL is rebuilt from (see the core module).
#[napi(object)]
pub struct RequestParts {
    pub forwarded_proto: Option<String>,
    pub forwarded_host: Option<String>,
    pub host: Option<String>,
    pub scheme: String,
    pub netloc: String,
    pub path: String,
    pub query: String,
}

impl RequestParts {
    fn core(&self) -> sv::RequestParts<'_> {
        sv::RequestParts {
            forwarded_proto: self.forwarded_proto.as_deref(),
            forwarded_host: self.forwarded_host.as_deref(),
            host: self.host.as_deref(),
            scheme: &self.scheme,
            netloc: &self.netloc,
            path: &self.path,
            query: &self.query,
        }
    }
}

#[napi(object)]
pub struct WebsocketSignedUrl {
    pub url: String,
    /// `[name, value]` pairs in query order.
    pub params: Vec<Vec<String>>,
}

#[napi]
pub fn webhook_url(parts: RequestParts) -> String {
    sv::webhook_url(&parts.core())
}

#[napi]
pub fn websocket_url_and_params(parts: RequestParts) -> WebsocketSignedUrl {
    let (url, params) = sv::websocket_url_and_params(&parts.core());
    WebsocketSignedUrl {
        url,
        params: params.into_iter().map(|(k, v)| vec![k, v]).collect(),
    }
}

#[napi]
pub fn raw_websocket_url(parts: RequestParts) -> String {
    sv::raw_websocket_url(&parts.core())
}

#[napi]
pub fn websocket_host(forwarded_host: Option<String>, host: Option<String>) -> String {
    sv::websocket_host(forwarded_host.as_deref(), host.as_deref())
}
