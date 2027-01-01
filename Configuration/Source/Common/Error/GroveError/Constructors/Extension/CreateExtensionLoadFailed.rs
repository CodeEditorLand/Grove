//! # Common::Error::GroveError::Constructors::Extension::CreateExtensionLoadFailed: extension error constructor
//!
//! ## Contract
//!
//! - Enum::CreateExtensionLoadFailed builds the corresponding Enum variant.
//!
//! ## Limits
//!
//! - Leaves optional fields unset; callers own recovery.

impl ErrorGroveErrorEnum {
	/// Create extension load failed error
	pub fn CreateExtensionLoadFailed(
		extension_id: impl Into<String>,

		reason: impl Into<String>,
	) -> Self {
		Self::ExtensionLoadFailed {
			extension_id: extension_id.into(),

			path: None,

			reason: reason.into(),
		}
	}
}

use crate::Common::Error::GroveError::ErrorGroveErrorEnum;
