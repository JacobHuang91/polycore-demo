//! The shared logic. No I/O here: each SDK does its own I/O and calls into this.

use std::fmt;

/// Version of the core, compiled in.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Masks a phone number, keeping the first 2 and last 4 characters: `+15551112222` -> `+1***2222`.
/// `None` or empty gives `""`; 6 characters or fewer gives `***`.
pub fn mask_phone(value: Option<&str>) -> String {
    let Some(value) = value.filter(|v| !v.is_empty()) else {
        return String::new();
    };
    let chars: Vec<char> = value.chars().collect();
    if chars.len() <= 6 {
        return "***".to_string();
    }
    let head: String = chars[..2].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}***{tail}")
}

#[derive(Debug, PartialEq, Eq)]
pub enum CoreError {
    EmptyName,
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CoreError::EmptyName => write!(f, "name must not be empty"),
        }
    }
}

impl std::error::Error for CoreError {}

/// Greets someone by name. An empty or blank name is an error, so each binding shows how
/// a core error reaches its language (`ValueError` in Python, `Error` in Node).
pub fn greet(name: &str) -> Result<String, CoreError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(CoreError::EmptyName);
    }
    Ok(format!("Hello, {name}! (polycore {})", version()))
}
