//! # API: the VS Code API facade for Grove
//!
//! ## Contract
//!
//! - `VSCodeAPIVersion` / `MinVSCodeAPIVersion` / `MaxVSCodeAPIVersion`:
//!   current (1.85.0), minimum (1.80.0) and maximum (1.90.0) supported VS Code
//!   API versions.
//! - `IsAPIVersionSupported(<Version>) -> bool`: parses a semantic version and
//!   returns whether it lies in the inclusive supported range.
//! - `utils::FromJSONValue<<T>>(<Value>) -> Result<T, String>` and
//!   `utils::ToJSONValue<<T>>(<Value>) -> Result<serde_json::Value, String>`:
//!   convert between JSON values and typed values.
//! - `utils::IsNull(<Value>) -> bool`: reports whether the value is JSON null.
//! - Refuses an unparsable or out-of-range API version when
//!   `IsAPIVersionSupported` returns `false` (mechanism: `match` on `parse`).
//! - Refuses a JSON conversion failure when the call returns an error string
//!   naming the failed operation (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `IsAPIVersionSupported` compares semantic versions only; it does not
//!   inspect the installed VS Code build.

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
			let min = MinVSCodeAPIVersion.parse::<semver::Version>().unwrap();

			let max = MaxVSCodeAPIVersion.parse::<semver::Version>().unwrap();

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
		G!(serde_json::from_value(value.clone())
			|> Context("Failed to deserialize JSON value"))
	}

	/// Convert a value to a JSON Value
	pub fn ToJSONValue<T:serde::Serialize>(
		value:&T,
	) -> Result<serde_json::Value, String> {
		G!(serde_json::to_value(value)
			|> Context("Failed to serialize to JSON value"))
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
