//! # VSCode::CommandSurface::DiagnosticCollection::SetRaw: set raw diagnostics
//!
//! ## Contract
//!
//! - `Struct::SetRaw(<Uri>, <Diagnostics>)`: forwards `diagnostics:set` from
//!   already-serialized JSON values.
//!
//! ## Limits
//!
//! - Does not deserialize the values into `Diagnostic`.

use super::Struct;

impl Struct {
	/// Set diagnostics for a resource from already-serialized JSON values.
	///
	/// Used by the API bridge, where the guest's diagnostic objects travel as
	/// JSON and do not need to be deserialized into the Rust `Diagnostic` DTO
	/// before being forwarded to Mountain.
	pub fn SetRaw(&self, uri:String, diagnostics:Vec<serde_json::Value>) {
		self.fire(
			"diagnostics:set",
			serde_json::json!({"diagnostics": diagnostics, "uri": uri}),
		);
	}
}
