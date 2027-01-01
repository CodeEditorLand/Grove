//! # VSCode::CommandSurface::DiagnosticCollection::Delete: delete diagnostics
//!
//! ## Contract
//!
//! - `Struct::delete(<URI>)`: forwards `diagnostics:delete`.
//!
//! ## Limits
//!
//! - Serialization failures are discarded.

impl CommandSurfaceDiagnosticCollection {

	/// Delete diagnostics for a resource
	pub fn delete(&self, uri:String) {
		self.fire("diagnostics:delete", serde_json::json!({"uri": uri}));
	}
}

use super::CommandSurfaceDiagnosticCollection;
