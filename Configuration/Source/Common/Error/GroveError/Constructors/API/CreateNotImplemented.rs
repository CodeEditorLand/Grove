//! # Common::Error::GroveError::Constructors::API::CreateNotImplemented: API error constructor
//!
//! ## Contract
//!
//! - Enum::CreateNotImplemented builds the corresponding Enum variant.
//!
//! ## Limits
//!
//! - Leaves optional fields unset; callers own recovery.

impl ErrorGroveErrorEnum {
	/// Create not implemented error
	pub fn CreateNotImplemented(feature: impl Into<String>) -> Self {
		Self::NotImplemented { feature: feature.into() }
	}
}

use crate::Common::Error::GroveError::ErrorGroveErrorEnum;
