//! # Common::Error::GroveError::Constructors::API::timeout: API error constructor
//!
//! ## Contract
//!
//! - Enum::timeout builds the corresponding Enum variant.
//!
//! ## Limits
//!
//! - Leaves optional fields unset; callers own recovery.

impl ErrorGroveErrorEnum {
	/// Create timeout error
	pub fn timeout(operation: impl Into<String>, timeout_ms: u64) -> Self {
		Self::Timeout { operation: operation.into(), timeout_ms }
	}
}

use crate::Common::Error::GroveError::ErrorGroveErrorEnum;
