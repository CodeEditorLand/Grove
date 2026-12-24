//! # Common::Error::GroveError::Constructors::Extension::CreateExtensionLoadFailed: extension error constructor
//!
//! ## Contract
//!
//! - Enum::CreateExtensionLoadFailed builds the corresponding Enum variant.
//!
//! ## Limits
//!
//! - Leaves optional fields unset; callers own recovery.

use crate::Common::Error::GroveError::Enum;

impl Enum {
	/// Create extension load failed error
	pub fn CreateExtensionLoadFailed(
		extension_id:impl Into<String>,

		reason:impl Into<String>,
	) -> Self {
		Self::ExtensionLoadFailed {
			extension_id:extension_id.into(),

			path:None,

			reason:reason.into(),
		}
	}
}
