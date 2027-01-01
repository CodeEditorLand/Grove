//! # Common::Error::GroveError::FromSerdeJSONError: serde_json error conversion
//!
//! ## Contract
//!
//! - `From<serde_json::Error>` yields `IOError` for I/O errors or
//!   `DeserializationError` otherwise.
//!
//! ## Limits
//!
//! - Leaves the path and type name unset (`"unknown"`).

/// Convert from serde_json::Error
impl From<serde_json::Error> for ErrorGroveErrorEnum {
	fn from(err: serde_json::Error) -> Self {
		if err.is_io() {
			Self::IOError {
				operation: "serde_json".to_string(),

				path: None,

				reason: err.to_string(),
			}
		} else {
			Self::DeserializationError {
				reason: err.to_string(),

				type_name: "unknown".to_string(),
			}
		}
	}
}

use super::ErrorGroveErrorEnum;
