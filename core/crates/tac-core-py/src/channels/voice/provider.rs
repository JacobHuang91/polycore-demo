//! `tac_core::channels::voice::provider`, exposed as `is_unconfigured_dialed_number`.

use pyo3::prelude::*;
use tac_core::channels::voice::provider;

#[pyfunction]
#[pyo3(signature = (dialed, phone_numbers))]
fn is_unconfigured_dialed_number(dialed: Option<&str>, phone_numbers: Vec<String>) -> bool {
    provider::is_unconfigured_dialed_number(dialed, &phone_numbers)
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(is_unconfigured_dialed_number, m)?)
}
