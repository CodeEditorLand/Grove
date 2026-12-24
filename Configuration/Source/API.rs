//! # API: the VS Code API facade for Grove
//!
//! ## Contract
//!
//! - `VSCodeAPIVersion::Const` / `MinVSCodeAPIVersion::Const` /
//!   `MaxVSCodeAPIVersion::Const`: current (1.85.0), minimum (1.80.0) and
//!   maximum (1.90.0) supported VS Code API versions.
//! - `IsAPIVersionSupported::Fn(<Version>) -> bool`: parses a semantic version
//!   and returns whether it lies in the inclusive supported range.
//! - `Utils::FromJSONValue::Fn<<T>>(<Value>) -> Result<T, String>` and
//!   `Utils::ToJSONValue::Fn<<T>>(<Value>) -> Result<serde_json::Value,
//!   String>`: convert between JSON values and typed values.
//! - `Utils::IsNull::Fn(<Value>) -> bool`: reports whether the value is JSON
//!   null.
//! - Refuses an unparsable or out-of-range API version when
//!   `IsAPIVersionSupported::Fn` returns `false` (mechanism: `match` on
//!   `parse`).
//! - Refuses a JSON conversion failure when the call returns an error string
//!   naming the failed operation (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `IsAPIVersionSupported::Fn` compares semantic versions only; it does not
//!   inspect the installed VS Code build.

pub mod IsAPIVersionSupported;

pub mod MaxVSCodeAPIVersion;

pub mod MinVSCodeAPIVersion;

pub mod Types;

pub mod Utils;

pub mod VSCode;

pub mod VSCodeAPIVersion;

#[cfg(test)]
mod Test;
