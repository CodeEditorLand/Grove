//! # API::Test: the API version and JSON utility tests
//!
//! ## Contract
//!
//! - Covers `VSCodeAPIVersion::Const`, `MinVSCodeAPIVersion::Const`,
//!   `MaxVSCodeAPIVersion::Const`, `IsAPIVersionSupported::Fn`,
//!   `Utils::ToJSONValue::Fn`, `Utils::FromJSONValue::Fn` and
//!   `Utils::IsNull::Fn`, plus the camelCase wire names of the JSON-facing API
//!   types.
//! - Leaves: `TestAPIVersionConstants`, `TestIsAPIVersionSupported`,
//!   `TestJSONUtils`, `TestIsNull`, `TestWireCamelCase`,
//!   `TestWireCamelCaseSurface`.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - Does not inspect the installed VS Code build.

/// The API version constants are non-empty.
mod TestAPIVersionConstants;

/// The supported API version range accepts 1.80.0 through 1.90.0 and refuses
/// versions outside it or unparsable input.
mod TestIsAPIVersionSupported;

/// The JSON conversion helpers round-trip a typed value.
mod TestJSONUtils;

/// `IsNull` recognises JSON null only.
mod TestIsNull;

/// The JSON-facing API types emit the camelCase wire names TypeScript expects
/// and still accept the old snake_case spellings.
mod TestWireCamelCase;

/// The remaining renamed document/file DTOs emit camelCase wire keys only.
mod TestWireCamelCaseSurface;
