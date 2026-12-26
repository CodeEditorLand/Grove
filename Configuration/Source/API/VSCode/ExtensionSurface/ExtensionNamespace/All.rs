//! # VSCode::ExtensionSurface::ExtensionNamespace::All: list the extensions
//!
//! ## Contract
//!
//! - `Struct::all() -> Vec<Extension>`: returns every registered extension in
//!   id order.
//!
//! ## Limits
//!
//! - Returns an empty list when the registry lock is poisoned.

impl Struct {

	/// Get all registered extensions, in id order.
	pub fn all(&self) -> Vec<Extension> {
		self.extensions
			.read()
			.map(|Map| Map.values().cloned().collect())
			.unwrap_or_default()
	}
}

use super::Struct;

use crate::API::VSCode::ExtensionSurface::Extension::Struct as Extension;
