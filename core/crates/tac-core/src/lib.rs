//! Logic shared by the Twilio Agent Connect SDKs.
//!
//! Pure functions only: no I/O, no async, no globals the caller can see. Each SDK
//! calls these through its binding (`core/python`, `core/node`) and keeps its own
//! public API, so moving a function here changes no SDK behavior.

pub mod redaction;
