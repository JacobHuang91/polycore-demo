//! `tac_core::adapters::prompt_builder`, exposed as `buildMemoryPrompt`,
//! `composeMemoryPrompt`, `profilePrompt` and `memoryPrompts`. The input is JSON (see the core module).

use napi::{Error, Result};
use napi_derive::napi;
use tac_core::adapters::prompt_builder::{
    build, build_memory_prompts, build_profile_prompt, compose, parse_input, PromptInput,
};

fn input(input_json: &str) -> Result<PromptInput> {
    parse_input(input_json).map_err(|e| Error::from_reason(e.to_string()))
}

#[napi]
pub fn build_memory_prompt(input_json: String) -> Result<Option<String>> {
    Ok(build(&input(&input_json)?))
}

#[napi]
pub fn compose_memory_prompt(system_prompt: Option<String>, input_json: String) -> Result<String> {
    Ok(compose(system_prompt.as_deref(), &input(&input_json)?))
}

#[napi]
pub fn profile_prompt(input_json: String) -> Result<Option<String>> {
    Ok(build_profile_prompt(&input(&input_json)?))
}

#[napi]
pub fn memory_prompts(input_json: String) -> Result<Vec<String>> {
    Ok(input(&input_json)?
        .memory
        .as_ref()
        .map(build_memory_prompts)
        .unwrap_or_default())
}
