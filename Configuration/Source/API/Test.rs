//! # API::Test: the API version and JSON utility tests
//!
//! ## Contract
//!
//! - Covers `VSCodeAPIVersion::Const`, `MinVSCodeAPIVersion::Const`,
//!   `MaxVSCodeAPIVersion::Const`, `IsAPIVersionSupported::Fn`,
//!   `Utils::ToJSONValue::Fn`, `Utils::FromJSONValue::Fn` and
//!   `Utils::IsNull::Fn`.
//! - Leaves: `TestApiVersionConstants`, `TestIsApiVersionSupported`,
//!   `TestJsonUtils`, `TestIsNull`.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - Does not inspect the installed VS Code build.

/// The API version constants are non-empty.
mod TestApiVersionConstants;

/// The supported API version range accepts 1.80.0 through 1.90.0 and refuses
/// versions outside it or unparsable input.
mod TestIsApiVersionSupported;

/// The JSON conversion helpers round-trip a typed value.
mod TestJsonUtils;

/// `IsNull` recognises JSON null only.
mod TestIsNull;
