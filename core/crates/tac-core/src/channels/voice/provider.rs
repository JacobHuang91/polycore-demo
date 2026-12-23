//! Inbound dialed-number check (`tac.channels.voice.provider.is_unconfigured_dialed_number`).

/// SIP and Twilio Client calls address the agent with a URI, not a phone
/// number, so `phone_numbers` can't vouch for them either way.
const NON_PHONE_ADDRESS_PREFIXES: &[&str] = &["sip:", "client:"];

/// Whether `dialed` is a phone number outside the configured `phone_numbers`.
pub fn is_unconfigured_dialed_number(dialed: Option<&str>, phone_numbers: &[String]) -> bool {
    let Some(dialed) = dialed.filter(|d| !d.is_empty()) else {
        return false;
    };
    let lower = dialed.to_lowercase();
    if NON_PHONE_ADDRESS_PREFIXES
        .iter()
        .any(|p| lower.starts_with(p))
    {
        return false;
    }
    !phone_numbers.iter().any(|n| n == dialed)
}
