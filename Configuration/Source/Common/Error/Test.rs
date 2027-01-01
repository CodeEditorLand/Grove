//! # Common::Error::Test: Grove error tests
//!
//! ## Contract
//!
//! - Covers error creation/`error_code`, display, retry classification and
//!   `From<std::io::Error>`.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here covers the `serde_json` conversion.

#[cfg(test)]
mod Test {
	#[test]
	fn test_error_creation() {
		assert_eq!(
			GroveError::CreateExtensionNotFound("test.ext").error_code(),

			"EXT_NOT_FOUND"
		);
	}

	#[test]
	fn test_error_display() {
		let err = GroveError::CreateActivationFailed("test.ext", "timeout");

		assert!(err.to_string().contains("test.ext"));

		assert!(err.to_string().contains("timeout"));
	}

	#[test]
	fn test_error_retryable() {
		let timeout = GroveError::timeout("test", 5000);

		assert!(timeout.IsTransient());

		assert!(timeout.IsRecoverable());

		let not_found = GroveError::CreateExtensionNotFound("test.ext");

		assert!(!not_found.IsTransient());

		assert!(!not_found.IsRecoverable());
	}

	#[test]
	fn test_io_error_conversion() {
		assert_eq!(
			GroveError::from(std::io::Error::new(
				std::io::ErrorKind::NotFound,

				"file not found"
			))
			.error_code(),

			"IO_ERROR"
		);
	}

	use crate::Common::Error::GroveError::ErrorGroveErrorEnum as GroveError;
}
