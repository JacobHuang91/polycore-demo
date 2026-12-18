//! Masking phone numbers and emails for logs (`tac.utils.redaction`).

pub const MASK: &str = "***";

/// Masks a phone number, keeping the first 2 and last 4 characters.
pub fn mask_phone(value: Option<&str>) -> String {
    let Some(value) = value.map(str::trim) else {
        return MASK.to_string();
    };
    let chars: Vec<char> = value.chars().collect();
    if chars.len() < 7 {
        return MASK.to_string();
    }
    let head: String = chars[..2].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}{MASK}{tail}")
}

/// Masks an email address, keeping the first character and the whole domain.
pub fn mask_email(value: Option<&str>) -> String {
    let Some(value) = value.map(str::trim) else {
        return MASK.to_string();
    };
    match value.find('@') {
        Some(at) if at > 0 => {
            let first = value.chars().next().expect("non-empty before @");
            format!("{first}{MASK}{}", &value[at..])
        }
        _ => MASK.to_string(),
    }
}

/// Masks an email if the value contains `@`, otherwise a phone number.
pub fn mask_address(value: Option<&str>) -> String {
    match value {
        Some(v) if !v.trim().is_empty() => {
            if v.contains('@') {
                mask_email(Some(v))
            } else {
                mask_phone(Some(v))
            }
        }
        _ => MASK.to_string(),
    }
}
