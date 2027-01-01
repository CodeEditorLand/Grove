//! # Common::Error::GroveError::Constructors::API::CreateInvalidArgument: API error constructor
//!
//! ## Contract
//!
//! - Enum::CreateInvalidArgument builds the corresponding Enum variant.
//!
//! ## Limits
//!
//! - Leaves optional fields unset; callers own recovery.

impl ErrorGroveErrorEnum {
	/// Create invalid argument error
	pub fn CreateInvalidArgument(
		argument_name: impl Into<String>,

		reason: impl Into<String>,
	) -> Self {
		Self::InvalidArgument {
			argument_name: argument_name.into(),

			reason: reason.into(),
		}
	}
}

use crate::Common::Error::GroveError::ErrorGroveErrorEnum;
