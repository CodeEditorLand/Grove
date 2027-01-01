//! # Common::Error::GroveError::Constructors::API::CreateAPIError: API error constructor
//!
//! ## Contract
//!
//! - Enum::CreateAPIError builds the corresponding Enum variant.
//!
//! ## Limits
//!
//! - Leaves optional fields unset; callers own recovery.

impl ErrorGroveErrorEnum {
	/// Create API error
	pub fn CreateAPIError(
		api_method: impl Into<String>,

		reason: impl Into<String>,
	) -> Self {
		Self::APIError {
			api_method: api_method.into(),

			error_code: None,

			reason: reason.into(),
		}
	}
}

use crate::Common::Error::GroveError::ErrorGroveErrorEnum;
