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

use super::Struct;

impl Struct {
	/// Number of active change-listener registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }
}
