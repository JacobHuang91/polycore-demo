//! `tac_core::server::signature_validation`, exposed as `webhook_url`,
//! `websocket_url_and_params`, `raw_websocket_url` and `websocket_host`.
//! Request parts are keyword-only.

use pyo3::prelude::*;
use tac_core::server::signature_validation::{self as sv, RequestParts};

macro_rules! parts {
    ($fp:expr, $fh:expr, $h:expr, $s:expr, $n:expr, $p:expr, $q:expr) => {
        RequestParts {
            forwarded_proto: $fp,
            forwarded_host: $fh,
            host: $h,
            scheme: $s,
            netloc: $n,
            path: $p,
            query: $q,
        }
    };
}

#[pyfunction]
#[pyo3(signature = (*, forwarded_proto, forwarded_host, host, scheme, netloc, path, query))]
fn webhook_url(
    forwarded_proto: Option<&str>,
    forwarded_host: Option<&str>,
    host: Option<&str>,
    scheme: &str,
    netloc: &str,
    path: &str,
    query: &str,
) -> String {
    sv::webhook_url(&parts!(
        forwarded_proto,
        forwarded_host,
        host,
        scheme,
        netloc,
        path,
        query
    ))
}

#[pyfunction]
#[pyo3(signature = (*, forwarded_proto, forwarded_host, host, scheme, netloc, path, query))]
fn websocket_url_and_params(
    forwarded_proto: Option<&str>,
    forwarded_host: Option<&str>,
    host: Option<&str>,
    scheme: &str,
    netloc: &str,
    path: &str,
    query: &str,
) -> (String, Vec<(String, String)>) {
    sv::websocket_url_and_params(&parts!(
        forwarded_proto,
        forwarded_host,
        host,
        scheme,
        netloc,
        path,
        query
    ))
}

#[pyfunction]
#[pyo3(signature = (*, forwarded_proto, forwarded_host, host, scheme, netloc, path, query))]
fn raw_websocket_url(
    forwarded_proto: Option<&str>,
    forwarded_host: Option<&str>,
    host: Option<&str>,
    scheme: &str,
    netloc: &str,
    path: &str,
    query: &str,
) -> String {
    sv::raw_websocket_url(&parts!(
        forwarded_proto,
        forwarded_host,
        host,
        scheme,
        netloc,
        path,
        query
    ))
}

#[pyfunction]
#[pyo3(signature = (forwarded_host, host))]
fn websocket_host(forwarded_host: Option<&str>, host: Option<&str>) -> String {
    sv::websocket_host(forwarded_host, host)
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(webhook_url, m)?)?;
    m.add_function(wrap_pyfunction!(websocket_url_and_params, m)?)?;
    m.add_function(wrap_pyfunction!(raw_websocket_url, m)?)?;
    m.add_function(wrap_pyfunction!(websocket_host, m)?)?;
    Ok(())
}
