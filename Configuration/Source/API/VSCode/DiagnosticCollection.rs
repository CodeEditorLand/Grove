//! # VSCode::DiagnosticCollection: one optionally named set of diagnostics
//!
//! ## Contract
//!
//! - `DiagnosticCollection::new(<Name>) -> Self`: builds a collection with an
//!   optional name and no transport.
//! - `NewWithTransport(<Name>, <Transport>) -> Self`: builds a collection whose
//!   mutations are forwarded to Mountain via `SendNoResponse`.
//! - `set(<Uri>, <Diagnostics>)`, `SetRaw(<Uri>, <Diagnostics>)`,
//!   `delete(<Uri>)`, `clear()` and `dispose()`:
//!   send `diagnostics:set`, `diagnostics:delete`, `diagnostics:clear` and
//!   `diagnostics:dispose` over the transport when one is wired; otherwise they
//!   are no-ops.
//! - `MUST NOT` block the caller on the transport: each notification is spawned
//!   as a background task.
//!
//! ## Limits
//!
//! - Does not store diagnostics locally or track delivery; serialization
//!   failures are discarded.
//! - Does not require a name; an absent name is sent as `null` in `clear` and
//!   `dispose`.

use std::sync::Arc;

use serde_json;

use crate::{
	API::Types::Diagnostic::Diagnostic,
	Transport::Strategy::Transport,
};

/// A set of diagnostics identified by an optional name and optionally wired to
/// a Mountain transport.
#[derive(Debug, Clone)]
pub struct DiagnosticCollection {
	/// The optional name of the diagnostic collection.
	name:Option<String>,

	/// Optional transport to Mountain for forwarding diagnostic notifications.
	transport:Option<Arc<Transport>>,
}

impl DiagnosticCollection {
	/// Create a new diagnostic collection.
	///
	/// # Arguments
	///
	/// * `name` - Optional name for the collection
	pub fn new(name:Option<String>) -> Self { Self { name, transport:None } }

	/// Create a new diagnostic collection wired to a Mountain transport.
	/// set/delete/clear/dispose calls are forwarded via `SendNoResponse`.
	pub fn NewWithTransport(
		name:Option<String>,

		transport:Arc<Transport>,
	) -> Self {
		Self { name, transport:Some(transport) }
	}

	/// Forward a notification to Mountain if a transport is wired.
	fn fire(&self, method:&str, params:serde_json::Value) {
		match &self.transport {
			Some(t) => {
				let msg =
					serde_json::json!({"method": method, "parameters": params});

				match serde_json::to_vec(&msg) {
					Ok(bytes) => {
						let t = Arc::clone(t);

						tokio::spawn(async move {
							let _ = t.SendNoResponse(&bytes).await;
						});
					},

					Err(_) => {},
				}
			},

			None => {},
		}
	}

	/// Set diagnostics for a resource
	pub fn set(&self, uri:String, diagnostics:Vec<Diagnostic>) {
		self.fire(
			"diagnostics:set",
			serde_json::json!({"diagnostics": diagnostics, "uri": uri}),
		);
	}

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

	/// Delete diagnostics for a resource
	pub fn delete(&self, uri:String) {
		self.fire("diagnostics:delete", serde_json::json!({"uri": uri}));
	}

	/// Clear all diagnostics in this collection
	pub fn clear(&self) {
		self.fire("diagnostics:clear", serde_json::json!({"name": self.name}));
	}

	/// Dispose the collection and release Mountain-side resources
	pub fn dispose(&self) {
		self.fire(
			"diagnostics:dispose",
			serde_json::json!({"name": self.name}),
		);
	}
}
