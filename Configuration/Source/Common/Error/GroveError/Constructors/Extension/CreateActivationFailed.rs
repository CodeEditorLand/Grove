//! # Common::Error::GroveError::Constructors::Extension::CreateActivationFailed: extension error constructor
//!
//! ## Contract
//!
//! - Enum::CreateActivationFailed builds the corresponding Enum variant.
//!
//! ## Limits
//!
//! - Leaves optional fields unset; callers own recovery.

impl ErrorGroveErrorEnum {
	/// Create activation failed error
	pub fn CreateActivationFailed(
		extension_id: impl Into<String>,

		reason: impl Into<String>,
	) -> Self {
		Self::ActivationFailed {
			extension_id: extension_id.into(),

			reason: reason.into(),
		}
	}
}

use crate::Common::Error::GroveError::ErrorGroveErrorEnum;
