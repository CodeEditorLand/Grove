//! # VSCode::ExtensionSurface::ExtensionNamespace::Register: store an extension
//!
//! ## Contract
//!
//! - `Struct::Register(<Extension>)`: stores the extension by its `id`,
//!   replacing an existing row with the same id.
//!
//! ## Limits
//!
//! - Does not validate the extension id.

impl ExtensionSurfaceExtensionNamespace {

	/// Register (or replace) an extension by its id.
	pub fn Register(&self, extension:Extension) {
		if let Ok(mut Map) = self.extensions.write() {
			let _ = Map.insert(extension.id.clone(), extension);
		}
	}
}

use super::ExtensionSurfaceExtensionNamespace;

use crate::API::VSCode::ExtensionSurface::Extension::ExtensionSurfaceExtension as Extension;
