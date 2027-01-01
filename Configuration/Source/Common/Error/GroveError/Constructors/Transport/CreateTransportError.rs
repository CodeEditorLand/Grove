//! # Common::Error::GroveError::Constructors::Transport::CreateTransportError: transport error constructor
//!
//! ## Contract
//!
//! - Enum::CreateTransportError builds the corresponding Enum variant.
//!
//! ## Limits
//!
//! - Leaves optional fields unset; callers own recovery.

impl ErrorGroveErrorEnum {
	/// Create transport error
	pub fn CreateTransportError(
		transport_type: impl Into<String>,

		reason: impl Into<String>,
	) -> Self {
		Self::TransportError {
			reason: reason.into(),

			transport_type: transport_type.into(),
		}
	}
}

use crate::Common::Error::GroveError::ErrorGroveErrorEnum;
