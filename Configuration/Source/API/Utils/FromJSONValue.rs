//! # API::Utils::FromJSONValue: deserialize a JSON value
//!
//! ## Contract
//!
//! - `Fn<T: DeserializeOwned>(<Value>) -> Result<T, String>`: converts a JSON
//!   value to a typed value, naming the failed operation on error.
//!
//! ## Limits
//!
//! - Clones the value before deserializing.

/// Convert a JSON Value to a specific type
pub fn Fn<T: serde::de::DeserializeOwned>(
	value: &serde_json::Value,
) -> Result<T, String> {
	G!(serde_json::from_value(value.clone())
		|> Context("Failed to deserialize JSON value"))
}
