//! # VSCode::WorkspaceSurface::WorkspaceConfiguration::Methods::Transport::Update: Update a configuration value via Mountain `configuration:update`
//!
//! ## Contract
//!
//! - Update a configuration value via Mountain `configuration:update`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Update a configuration value via Mountain `configuration:update`
	/// (fire-and-forget). Returns an error when no transport is wired.
	pub async fn update(
		&self,

		key:String,

		value:serde_json::Value,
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

		tokio::spawn(async move {
			let _ = t2.SendNoResponse(&bytes).await;
		});

		Ok(())
	}
}

use crate::API::VSCode::WorkspaceSurface::WorkspaceConfiguration::Struct;

use std::sync::{Arc, RwLock};

use bbtree::unsync::BBTreeMap;
use serde_json;

use crate::Transport::Strategy::Transport::Enum as Transport;
