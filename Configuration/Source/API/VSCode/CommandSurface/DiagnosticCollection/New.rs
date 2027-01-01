//! # VSCode::CommandSurface::DiagnosticCollection::New: a local collection
//!
//! ## Contract
//!
//! - `Struct::new(<Name>) -> Self`: builds a collection with an optional name
//!   and no transport.
//!
//! ## Limits
//!
//! - Does not forward notifications.

impl CommandSurfaceDiagnosticCollection {
	/// Create a new diagnostic collection.
	///
	/// # Arguments
	///
	/// * `name` - Optional name for the collection
	pub fn new(name: Option<String>) -> Self { Self { name, transport: None } }
}

use super::CommandSurfaceDiagnosticCollection;
