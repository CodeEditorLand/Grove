//! # VSCode::CommandSurface::DiagnosticCollection::Dispose: dispose the collection
//!
//! ## Contract
//!
//! - `Struct::dispose()`: forwards `diagnostics:dispose` with the collection
//!   name.
//!
//! ## Limits
//!
//! - A no-op without a transport.

impl CommandSurfaceDiagnosticCollection {

	/// Dispose the collection and release Mountain-side resources
	pub fn dispose(&self) {
		self.fire(
			"diagnostics:dispose",

			serde_json::json!({"name": self.name}),
		);
	}
}

use super::CommandSurfaceDiagnosticCollection;
