//! # Common::Error::GroveError::Constructors::Api::CreateNotImplemented: API error constructor
//!
//! ## Contract
//!
//! - Enum::CreateNotImplemented builds the corresponding Enum variant.
//!
//! ## Limits
//!
//! - Leaves optional fields unset; callers own recovery.

use crate::Common::Error::GroveError::Enum;

impl Enum {
	/// Create not implemented error
	pub fn CreateNotImplemented(feature:impl Into<String>) -> Self {
		Self::NotImplemented { feature:feature.into() }
	}
}
