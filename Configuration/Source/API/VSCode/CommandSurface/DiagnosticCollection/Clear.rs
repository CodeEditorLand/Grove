//! # VSCode::CommandSurface::DiagnosticCollection::Clear: clear the collection
//!
//! ## Contract
//!
//! - `Struct::clear()`: forwards `diagnostics:clear` with the collection name.
//!
//! ## Limits
//!
//! - A no-op without a transport.

impl CommandSurfaceDiagnosticCollection {

	/// Clear all diagnostics in this collection
	pub fn clear(&self) {
		self.fire("diagnostics:clear", serde_json::json!({"name": self.name}));
	}
}

use super::CommandSurfaceDiagnosticCollection;
