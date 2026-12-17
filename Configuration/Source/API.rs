//! # API: the VS Code API facade for Grove
//!
//! ## What this is
//!
//! The module interface for the VS Code API facade and types compatible with
//! Cocoon: `Types`/`VSCode` children, the supported API version range
//! (1.80.0–1.90.0, current 1.85.0), `IsAPIVersionSupported` and JSON
//! conversion helpers.
//!
//! ## What it refuses
//!
//! - An unparsable or out-of-range API version: `IsAPIVersionSupported`
//!   returns `false`; `FromJSONValue` returns a formatted error string.

pub mod Types;

pub mod VSCode;

/// VS Code API version compatibility
pub const VSCodeAPIVersion:&str = "1.85.0";

/// Minimum supported VS Code API version
pub const MinVSCodeAPIVersion:&str = "1.80.0";

/// Maximum supported VS Code API version
pub const MaxVSCodeAPIVersion:&str = "1.90.0";

/// Check if an API version is supported
pub fn IsAPIVersionSupported(version:&str) -> bool {
	match version.parse::<semver::Version>() {
		Ok(v) => {
			let min =
				MinVSCodeAPIVersion.parse::<semver::Version>().unwrap();

			let max =
				MaxVSCodeAPIVersion.parse::<semver::Version>().unwrap();

			v >= min && v <= max
		},

		Err(_) => false,
	}
}

/// Common VS Code API utilities
pub mod utils {

	/// Convert a JSON Value to a specific type
	pub fn FromJSONValue<T:serde::de::DeserializeOwned>(
		value:&serde_json::Value,
	) -> Result<T, String> {
		serde_json::from_value(value.clone())
			.map_err(|e| format!("Failed to deserialize JSON value: {}", e))
	}

	/// Convert a value to a JSON Value
	pub fn ToJSONValue<T:serde::Serialize>(
		value:&T,
	) -> Result<serde_json::Value, String> {
		serde_json::to_value(value)
			.map_err(|e| format!("Failed to serialize to JSON value: {}", e))
	}

	/// Check if a JSON value is null
	pub fn IsNull(value:&serde_json::Value) -> bool {
		matches!(value, serde_json::Value::Null)
	}
}

#[cfg(test)]
mod Test {

	use super::*;

	#[test]
	fn test_api_version_constants() {
		assert!(!VSCodeAPIVersion.is_empty());

		assert!(!MinVSCodeAPIVersion.is_empty());

		assert!(!MaxVSCodeAPIVersion.is_empty());
	}

	#[test]
	fn test_is_api_version_supported() {
		assert!(IsAPIVersionSupported("1.85.0"));

		assert!(IsAPIVersionSupported("1.80.0"));

		assert!(IsAPIVersionSupported("1.90.0"));

		assert!(!IsAPIVersionSupported("1.79.0"));

		assert!(!IsAPIVersionSupported("1.91.0"));

		assert!(!IsAPIVersionSupported("invalid"));
	}

	#[test]
	fn test_json_utils() {
		use serde::{Deserialize, Serialize};

		#[derive(Debug, Serialize, Deserialize, PartialEq)]
		struct TestValue {
			value:i32,
		}

		let value = TestValue { value:42 };

		let json = utils::ToJSONValue(&value).unwrap();

		assert_eq!(json["value"], 42);

		let recovered:TestValue = utils::FromJSONValue(&json).unwrap();

		assert_eq!(recovered, value);
	}

	#[test]
	fn test_is_null() {
		assert!(utils::IsNull(&serde_json::Value::Null));

		assert!(!utils::IsNull(&serde_json::json!(42)));
	}
}
