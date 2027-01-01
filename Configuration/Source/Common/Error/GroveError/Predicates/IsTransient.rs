//! # Common::Error::GroveError::Predicates::IsTransient: transience predicate
//!
//! ## Contract
//!
//! - `Enum::IsTransient(&self) -> bool`: true for `Timeout`, `TransportError`
//!   and `ConnectionError`.
//!
//! ## Limits
//!
//! - Predicate only; does not retry.

impl ErrorGroveErrorEnum {

	/// Check if error is transient (can be retried)
	pub fn IsTransient(&self) -> bool {
		matches!(
			self,

			Self::Timeout { .. }
				| Self::TransportError { .. }
				| Self::ConnectionError { .. }
		)
	}
}

use crate::Common::Error::GroveError::ErrorGroveErrorEnum;
