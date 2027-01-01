//! # Common::Error::GroveError::Constructors::Extension::CreateExtensionNotFound: extension error constructor
//!
//! ## Contract
//!
//! - Enum::CreateExtensionNotFound builds the corresponding Enum variant.
//!
//! ## Limits
//!
//! - Leaves optional fields unset; callers own recovery.

impl ErrorGroveErrorEnum {
	/// Create extension not found error
	pub fn CreateExtensionNotFound(extension_id: impl Into<String>) -> Self {
		Self::ExtensionNotFound {
			extension_id: extension_id.into(),

			message: None,
		}
	}
}

use crate::Common::Error::GroveError::ErrorGroveErrorEnum;
