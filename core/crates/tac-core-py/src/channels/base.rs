//! `tac_core::channels::base`, exposed as `resolve_outbound_from`.

use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use tac_core::channels::base::{self, SenderError};

/// Raises `ValueError` for a sender outside the allowlist and `RuntimeError`
/// when there is no default, as `BaseChannel._resolve_outbound_from` did.
#[pyfunction]
#[pyo3(signature = (requested, allowlist, default, channel))]
fn resolve_outbound_from(
    requested: Option<&str>,
    allowlist: Vec<String>,
    default: Option<&str>,
    channel: &str,
) -> PyResult<String> {
    base::resolve_outbound_from(requested, &allowlist, default, channel).map_err(|e| match e {
        SenderError::NotConfigured(m) => PyValueError::new_err(m),
        SenderError::NoDefault(m) => PyRuntimeError::new_err(m),
    })
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(resolve_outbound_from, m)?)
}
