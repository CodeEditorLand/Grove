//! # Common::Traits::Test: shared trait tests
//!
//! ## Contract
//!
//! - Covers `GroveError` display, `Serializable` round-trip and
//!   `Retryable::ExecuteWithRetry`.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here covers the marker traits.

#[cfg(test)]
mod Test {
	#[test]
	fn test_grove_error_display() {
		assert_eq!(
			GroveError::ExtensionNotFound("test.ext".to_string()).to_string(),

			"Extension not found: test.ext"
		);

		assert_eq!(GroveError::Timeout.to_string(), "Operation timed out");
	}

	#[test]
	fn test_serializable_trait() {
		#[derive(Serialize, Deserialize, PartialEq, Debug)]
		struct TestStruct {
			value:i32,
		}

		let test = TestStruct { value:42 };

		let json = test.ToJSON().unwrap();

		let deserialized:TestStruct = TestStruct::FromJSON(&json).unwrap();

		assert_eq!(test, deserialized);
	}

	#[test]
	fn test_retryable_execute_with_retry() {
		let mut attempt_count = 0;

		let result = RetryableTrait.ExecuteWithRetry(
			|| {
				attempt_count += 1;

				if attempt_count < 3 { Err("Not ready") } else { Ok("Success") }
			},

			5,

			100,
		);

		assert!(result.is_ok());

		assert_eq!(result.unwrap(), "Success");

		assert_eq!(attempt_count, 3);
	}

	use serde::{Deserialize, Serialize};

	use crate::Common::Traits::{
		Error::GroveError::ErrorGroveErrorEnumType as GroveError,
		Operation::{
			Retryable::OperationRetryable as Retryable,
			RetryableTrait::OperationRetryableTrait as RetryableTrait,
			Serializable::OperationSerializable as Serializable,
		},
	};
}
