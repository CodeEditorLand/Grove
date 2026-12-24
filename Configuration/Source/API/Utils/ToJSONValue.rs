//! # API::Utils::ToJSONValue: serialize a typed value
//!
//! ## Contract
//!
//! - `Fn<T: Serialize>(<Value>) -> Result<serde_json::Value, String>`:
//!   converts a value to a JSON value, naming the failed operation on error.
//!
//! ## Limits
//!
//! - Serializes the value as given.

/// Convert a value to a JSON Value
pub fn Fn<T:serde::Serialize>(
	value:&T,
) -> Result<serde_json::Value, String> {
	G!(serde_json::to_value(value)
		|> Context("Failed to serialize to JSON value"))
}
