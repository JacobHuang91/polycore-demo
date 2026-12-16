//! Python binding, built as the private module `polycore._core`. Converts types and calls the core.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

#[pyfunction]
fn version() -> &'static str {
    polycore::version()
}

#[pyfunction]
#[pyo3(signature = (value=None))]
fn mask_phone(value: Option<&str>) -> String {
    polycore::mask_phone(value)
}

#[pyfunction]
fn greet(name: &str) -> PyResult<String> {
    polycore::greet(name).map_err(|e| PyValueError::new_err(e.to_string()))
}

#[pymodule]
fn _core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(version, m)?)?;
    m.add_function(wrap_pyfunction!(mask_phone, m)?)?;
    m.add_function(wrap_pyfunction!(greet, m)?)?;
    Ok(())
}
