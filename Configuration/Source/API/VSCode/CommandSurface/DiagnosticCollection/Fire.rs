//! # VSCode::CommandSurface::DiagnosticCollection::Fire: forward one notification
//!
//! ## Contract
//!
//! - `Struct::fire(<Method>, <Params>)`: spawns one `SendNoResponse` JSON
//!   notification when a transport is wired; serialization failures are
//!   discarded.
//!
//! ## Limits
//!
//! - Never blocks the caller and does not track delivery.

impl CommandSurfaceDiagnosticCollection {
	/// Forward a notification to Mountain if a transport is wired.
	pub(super) fn fire(&self, method: &str, params: serde_json::Value) {
		match &self.transport {
			Some(t) => {
				let msg =
					serde_json::json!({"method": method, "parameters": params});

				match serde_json::to_vec(&msg) {
					Ok(bytes) => {
						let t = Arc::clone(t);

						let _ = Hosted::Execution::Spawn::Owned(
							Hosted::Execution::Lane::ExecutionLane::Background,
							async move {
								let _ = t.SendNoResponse(&bytes).await;
							},
						)
						.expect("Grove task requires a Tokio runtime");
					},

					Err(_) => {},
				}
			},

			None => {},
		}
	}
}

use std::sync::Arc;

use super::CommandSurfaceDiagnosticCollection;
