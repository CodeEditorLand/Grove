//! # VSCode::CommandSurface::DiagnosticCollection::Set: set diagnostics
//!
//! ## Contract
//!
//! - `Struct::set(<URI>, <Diagnostics>)`: forwards `diagnostics:set`.
//!
//! ## Limits
//!
//! - Serialization failures are discarded.

impl CommandSurfaceDiagnosticCollection {

	/// Set diagnostics for a resource
	pub fn set(&self, uri:String, diagnostics:Vec<Diagnostic>) {
		self.fire(
			"diagnostics:set",

			serde_json::json!({"diagnostics": diagnostics, "uri": uri}),
		);
	}
}

use super::CommandSurfaceDiagnosticCollection;

use crate::API::Types::Diagnostic::Diagnostic::DiagnosticDiagnostic as Diagnostic;
