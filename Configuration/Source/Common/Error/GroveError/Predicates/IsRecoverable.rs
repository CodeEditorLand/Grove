//! # Common::Error::GroveError::Predicates::IsRecoverable: recoverability predicate
//!
//! ## Contract
//!
//! - `Enum::IsRecoverable(&self) -> bool`: true for `Timeout`,
//!   `TransportError`, `ConnectionError` and `ResourceExhausted`.
//!
//! ## Limits
//!
//! - Predicate only; does not retry.

use crate::Common::Error::GroveError::Enum;

impl Enum {
	/// Check if error is recoverable
	pub fn IsRecoverable(&self) -> bool {
		matches!(
			self,
			Self::Timeout { .. }
				| Self::TransportError { .. }
				| Self::ConnectionError { .. }
				| Self::ResourceExhausted { .. }
		)
	}
}
