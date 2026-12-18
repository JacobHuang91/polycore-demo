//! Python binding of `tac-core`: only converts types. Built into the Python
//! SDK's package as the private module `tac._tac_core` (see python/pyproject.toml).

use pyo3::prelude::*;

mod utils;

#[pymodule]
fn _tac_core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    utils::redaction::register(m)
}
