//! Building the memory prompt (`tac.adapters.prompt_builder.MemoryPromptBuilder`,
//! with `ConversationSession.build_profile_prompt` and
//! `TACMemoryResponse.build_memory_prompts`).
//!
//! The SDK reads its own session and memory objects and passes the plain data
//! in as JSON:
//!
//! ```json
//! {
//!   "profile_traits": {"Contact": {"name": "Ana"}},
//!   "trait_groups": ["Contact"],
//!   "memory": {
//!     "observations": ["Prefers email"],
//!     "summaries": ["Asked about billing"],
//!     "communications": [{"author_type": "CUSTOMER", "text": "Hi"}]
//!   }
//! }
//! ```
//!
//! `profile_traits` is `null` when there is no profile, `trait_groups` is
//! `null` for no filter, and `memory` is `null` when there is no memory
//! response. Trait values are written as Python's `str(value)`.

use serde::Deserialize;
use serde_json::{Map, Value};

use crate::utils::pyfmt::py_str;

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PromptInput {
    pub profile_traits: Option<Map<String, Value>>,
    pub trait_groups: Option<Vec<String>>,
    pub memory: Option<MemoryInput>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct MemoryInput {
    pub observations: Vec<Value>,
    pub summaries: Vec<Value>,
    pub communications: Vec<CommunicationInput>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CommunicationInput {
    pub author_type: Option<String>,
    pub text: Option<String>,
}

/// The input JSON could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptInputError(pub String);

impl std::fmt::Display for PromptInputError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid prompt input: {}", self.0)
    }
}

impl std::error::Error for PromptInputError {}

pub fn parse_input(input_json: &str) -> Result<PromptInput, PromptInputError> {
    serde_json::from_str(input_json).map_err(|e| PromptInputError(e.to_string()))
}

/// The memory prompt, or `None` when there is nothing to show.
pub fn build(input: &PromptInput) -> Option<String> {
    let mut sections: Vec<String> = Vec::new();
    if let Some(profile) = build_profile_prompt(input) {
        sections.push(profile);
    }
    if let Some(memory) = &input.memory {
        sections.extend(build_memory_prompts(memory));
    }
    if sections.is_empty() {
        return None;
    }
    Some(assemble_prompt(&sections))
}

/// `system_prompt` followed by the memory prompt, either one alone when the
/// other is empty, or `""` when both are.
pub fn compose(system_prompt: Option<&str>, input: &PromptInput) -> String {
    let memory = build(input).unwrap_or_default();
    let system = system_prompt.unwrap_or_default();
    match (system.is_empty(), memory.is_empty()) {
        (true, _) => memory,
        (false, true) => system.to_string(),
        (false, false) => format!("{system}\n\n{memory}"),
    }
}

/// The "Customer Profile" section alone (`ConversationSession.build_profile_prompt`).
pub fn build_profile_prompt(input: &PromptInput) -> Option<String> {
    let traits = input.profile_traits.as_ref()?;
    let lines: Vec<String> = traits
        .iter()
        .filter(|(key, value)| {
            !value.is_null()
                && input
                    .trait_groups
                    .as_ref()
                    .map_or(true, |groups| groups.iter().any(|g| g == *key))
        })
        .map(|(key, value)| format!("- {key}: {}", py_str(value)))
        .collect();
    if lines.is_empty() {
        return None;
    }
    Some(section(
        "## Customer Profile",
        "Information about this customer:",
        lines,
    ))
}

/// The memory sections alone (`TACMemoryResponse.build_memory_prompts`).
pub fn build_memory_prompts(memory: &MemoryInput) -> Vec<String> {
    let mut sections = Vec::new();
    if !memory.observations.is_empty() {
        sections.push(section(
            "## Key Observations",
            "Important notes about the customer from previous interactions:",
            memory
                .observations
                .iter()
                .map(|o| format!("- {}", py_str(o)))
                .collect(),
        ));
    }
    if !memory.summaries.is_empty() {
        sections.push(section(
            "## Past Conversation Summaries",
            "Summaries of previous conversations with this customer:",
            memory
                .summaries
                .iter()
                .map(|s| format!("- {}", py_str(s)))
                .collect(),
        ));
    }
    if !memory.communications.is_empty() {
        sections.push(section(
            "## Recent Message History",
            "Recent messages exchanged with this customer:",
            memory
                .communications
                .iter()
                .map(|c| {
                    // Anything but a CUSTOMER author, or no author, is the assistant.
                    let role = if c.author_type.as_deref() == Some("CUSTOMER") {
                        "User"
                    } else {
                        "Assistant"
                    };
                    format!("{role}: {}", c.text.as_deref().unwrap_or_default())
                })
                .collect(),
        ));
    }
    sections
}

fn section(heading: &str, intro: &str, lines: Vec<String>) -> String {
    let mut all = vec![heading.to_string(), intro.to_string()];
    all.extend(lines);
    all.join("\n")
}

fn assemble_prompt(sections: &[String]) -> String {
    format!(
        "# Customer Context\n\
         You have access to the following information about this customer from previous \
         interactions:\n\n{}",
        sections.join("\n\n")
    )
}
