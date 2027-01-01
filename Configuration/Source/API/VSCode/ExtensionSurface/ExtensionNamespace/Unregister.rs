//! # VSCode::ExtensionSurface::ExtensionNamespace::Unregister: remove an extension
//!
//! ## Contract
//!
//! - `Struct::Unregister(<ID>) -> bool`: removes the extension and reports
//!   whether it was present.
//!
//! ## Limits
//!
//! - Reports `false` when the registry lock is poisoned.

impl ExtensionSurfaceExtensionNamespace {

	/// Remove an extension by id; reports whether it was present.
	pub fn Unregister(&self, extension_id:&str) -> bool {
		self.extensions
			.write()
			.map(|mut Map| Map.remove(extension_id).is_some())
			.unwrap_or(false)
	}
}

use super::ExtensionSurfaceExtensionNamespace;
