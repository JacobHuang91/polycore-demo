//! `tac_core::adapters::prompt_builder`, exposed as `build_memory_prompt`,
//! `compose_memory_prompt`, `profile_prompt` and `memory_prompts`. The input is JSON (see the core module).

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use tac_core::adapters::prompt_builder::{
    build, build_memory_prompts, build_profile_prompt, compose, parse_input, PromptInput,
};

fn input(input_json: &str) -> PyResult<PromptInput> {
    parse_input(input_json).map_err(|e| PyValueError::new_err(e.to_string()))
}

#[pyfunction]
fn build_memory_prompt(input_json: &str) -> PyResult<Option<String>> {
    Ok(build(&input(input_json)?))
}

#[pyfunction]
#[pyo3(signature = (system_prompt, input_json))]
fn compose_memory_prompt(system_prompt: Option<&str>, input_json: &str) -> PyResult<String> {
    Ok(compose(system_prompt, &input(input_json)?))
}

#[pyfunction]
fn profile_prompt(input_json: &str) -> PyResult<Option<String>> {
    Ok(build_profile_prompt(&input(input_json)?))
}

#[pyfunction]
fn memory_prompts(input_json: &str) -> PyResult<Vec<String>> {
    Ok(input(input_json)?
        .memory
        .as_ref()
        .map(build_memory_prompts)
        .unwrap_or_default())
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(build_memory_prompt, m)?)?;
    m.add_function(wrap_pyfunction!(compose_memory_prompt, m)?)?;
    m.add_function(wrap_pyfunction!(profile_prompt, m)?)?;
    m.add_function(wrap_pyfunction!(memory_prompts, m)?)?;
    Ok(())
}
