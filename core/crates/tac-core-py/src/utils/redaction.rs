//! `tac_core::utils::redaction`, exposed as `tac._tac_core.mask_*`.

use pyo3::prelude::*;
use tac_core::utils::redaction;

#[pyfunction]
#[pyo3(signature = (value=None))]
fn mask_phone(value: Option<&str>) -> String {
    redaction::mask_phone(value)
}

#[pyfunction]
#[pyo3(signature = (value=None))]
fn mask_email(value: Option<&str>) -> String {
    redaction::mask_email(value)
}

#[pyfunction]
#[pyo3(signature = (value=None))]
fn mask_address(value: Option<&str>) -> String {
    redaction::mask_address(value)
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(mask_phone, m)?)?;
    m.add_function(wrap_pyfunction!(mask_email, m)?)?;
    m.add_function(wrap_pyfunction!(mask_address, m)?)?;
    Ok(())
}
