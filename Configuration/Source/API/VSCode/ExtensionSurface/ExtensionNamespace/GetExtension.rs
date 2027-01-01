//! # VSCode::ExtensionSurface::ExtensionNamespace::GetExtension: look up an extension
//!
//! ## Contract
//!
//! - `Struct::GetExtension(<ExtensionID>) -> Option<Extension>`: returns the
//!   registered extension for that id, or `None`.
//!
//! ## Limits
//!
//! - Matches the exact id string; it does not normalise case.

impl ExtensionSurfaceExtensionNamespace {

	/// Get an extension by id.
	pub fn GetExtension(&self, extension_id:String) -> Option<Extension> {
		self.extensions
			.read()
			.ok()
			.and_then(|Map| Map.get(&extension_id).cloned())
	}
}

use super::ExtensionSurfaceExtensionNamespace;

use crate::API::VSCode::ExtensionSurface::Extension::ExtensionSurfaceExtension as Extension;
