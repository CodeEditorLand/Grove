//! # Common::Error::GroveError::FromIOError: I/O error conversion
//!
//! ## Contract
//!
//! - `From<std::io::Error>` yields `IOError` with operation `"unknown"`.
//!
//! ## Limits
//!
//! - Leaves the path unset.

/// Convert from std::io::Error
impl From<std::io::Error> for ErrorGroveErrorEnum {
	fn from(err: std::io::Error) -> Self {
		Self::IOError {
			operation: "unknown".to_string(),

			path: None,

			reason: err.to_string(),
		}
	}
}

use super::ErrorGroveErrorEnum;
