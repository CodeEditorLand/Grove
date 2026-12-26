//! # API::Utils::IsNull: test for JSON null
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> bool`: reports whether the value is JSON null.
//!
//! ## Limits
//!
//! - Recognises only `serde_json::Value::Null`.

/// Check if a JSON value is null
pub fn Fn(value:&serde_json::Value) -> bool {

	matches!(value, serde_json::Value::Null)
}
