//! # VSCode::CommandSurface::DiagnosticCollection::Delete: delete diagnostics
//!
//! ## Contract
//!
//! - `Struct::delete(<Uri>)`: forwards `diagnostics:delete`.
//!
//! ## Limits
//!
//! - Serialization failures are discarded.

use super::Struct;

impl Struct {
	/// Delete diagnostics for a resource
	pub fn delete(&self, uri:String) {
		self.fire("diagnostics:delete", serde_json::json!({"uri": uri}));
	}
}
