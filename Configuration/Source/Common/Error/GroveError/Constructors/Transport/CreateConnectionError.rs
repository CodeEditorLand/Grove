//! # Common::Error::GroveError::Constructors::Transport::CreateConnectionError: transport error constructor
//!
//! ## Contract
//!
//! - Enum::CreateConnectionError builds the corresponding Enum variant.
//!
//! ## Limits
//!
//! - Leaves optional fields unset; callers own recovery.

impl ErrorGroveErrorEnum {
	/// Create connection error
	pub fn CreateConnectionError(
		endpoint: impl Into<String>,

		reason: impl Into<String>,
	) -> Self {
		Self::ConnectionError {
			endpoint: endpoint.into(),

			reason: reason.into(),
		}
	}
}

use crate::Common::Error::GroveError::ErrorGroveErrorEnum;
