//! # VSCode::WorkspaceSurface::WorkspaceConfiguration::Methods::Transport::Update: update a configuration value via Mountain `configuration:update` (fire-and-forget)
//!
//! ## Contract
//!
//! - update a configuration value via Mountain `configuration:update`
//!   (fire-and-forget).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspaceConfiguration {
	/// Update a configuration value via Mountain `configuration:update`
	/// (fire-and-forget). Returns an error when no transport is wired.
	pub async fn update(
		&self,

		key: String,

		value: serde_json::Value,
	) -> Result<(), String> {
		let t = G!(Let_Some(&self.transport, t, {
			return Err("No transport wired".to_string());
		}));

		let msg = serde_json::json!({
			"method": "configuration:update",
			"parameters": { "key": key, "section": self.section, "value": value }
		});

		let bytes = G!(serde_json::to_vec(&msg) |> Text)?;

		self.Invalidate(&key);

		let t2 = Arc::clone(t);

		let _ = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				let _ = t2.SendNoResponse(&bytes).await;
			},
		)
		.expect("Grove task requires a Tokio runtime");

		Ok(())
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::WorkspaceSurface::WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
