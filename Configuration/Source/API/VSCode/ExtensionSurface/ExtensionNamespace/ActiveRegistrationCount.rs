//! # VSCode::ExtensionSurface::ExtensionNamespace::ActiveRegistrationCount: listener count
//!
//! ## Contract
//!
//! - `Struct::ActiveRegistrationCount() -> usize`: number of stored change
//!   listeners.
//!
//! ## Limits
//!
//! - Counts listeners only, not extensions.

impl ExtensionSurfaceExtensionNamespace {

	/// Number of active change-listener registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }
}

use super::ExtensionSurfaceExtensionNamespace;
