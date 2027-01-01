//! # VSCode::WindowSurface::OutputChannel::Notify: forward one notification
//!
//! ## Contract
//!
//! - `Struct::Notify(<Method>, <Parameters>)`: spawns one `SendNoResponse` JSON
//!   notification when a transport is wired; serialization failures are
//!   discarded.
//!
//! ## Limits
//!
//! - Never blocks the caller and does not track delivery.

impl WindowSurfaceOutputChannel {

	/// Send one `SendNoResponse` JSON notification for this channel when a
	/// transport is wired; serialization failures are discarded.
	pub(in crate::API::VSCode::WindowSurface::OutputChannel) fn Notify(
		&self,

		method:&str,

		parameters:serde_json::Value,
	) {
		let Some(t) = &self.transport else {
			return;
		};

		let msg =
			serde_json::json!({ "method": method, "parameters": parameters });

		let Ok(bytes) = serde_json::to_vec(&msg) else {
			return;
		};

		let t = Arc::clone(t);

		let _ = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,

			async move {
				let _ = t.SendNoResponse(&bytes).await;
			},
		)
		.expect("Grove task requires a Tokio runtime");
	}
}

use std::sync::Arc;

use crate::API::VSCode::WindowSurface::OutputChannel::WindowSurfaceOutputChannel;
