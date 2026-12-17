//! Python binding of `tac-core`. The Python API lives in `python/tac_core`; this
//! module only exposes the Rust functions as `tac_core._native`.

use pyo3::prelude::*;

/// Mask `<Parameter value="...">` contents in TwiML, keeping the names.
#[pyfunction]
fn redact_twiml_parameters(twiml: &str) -> String {
    tac_core::redaction::redact_twiml_parameters(twiml)
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("MASK", tac_core::redaction::MASK)?;
    m.add_function(wrap_pyfunction!(redact_twiml_parameters, m)?)?;
    Ok(())
}
