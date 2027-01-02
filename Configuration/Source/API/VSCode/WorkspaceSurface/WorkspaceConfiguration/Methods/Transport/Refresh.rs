//! # VSCode::WorkspaceSurface::WorkspaceConfiguration::Methods::Transport::Refresh: fetch the whole section (or the whole configuration when no section is set) from Mountain through `configuration:get` and replace the cache
//!
//! ## Contract
//!
//! - fetch the whole section (or the whole configuration when no section is
//!   set) from Mountain through `configuration:get` and replace the cache.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspaceConfiguration {
	/// Fetch the whole section (or the whole configuration when no section is
	/// set) from Mountain through `configuration:get` and replace the cache.
	pub async fn Refresh(&self) -> Result<(), String> {
		let t = G!(Let_Some(&self.transport, t, {
			return Err("No transport wired".to_string());
		}));

		let msg = serde_json::json!({
			"method": "configuration:get",
			"parameters": { "key": null, "section": self.section }
		});

		let bytes = G!(serde_json::to_vec(&msg) |> Text)?;

		let response = G!(t.send(&bytes).await |> Text)?;

		let Value: serde_json::Value =
			G!(serde_json::from_slice(&response) |> Text)?;

		let Some(Object) = Value.as_object() else {
			return Err("Configuration response is not an object".to_string());
		};

		let mut Cache = self
			.cache
			.write()
			.map_err(|_| "Configuration cache poisoned".to_string())?;

		Cache.clear();

		for (Key, Value) in Object {
			let _ = Cache.insert(Key.clone(), Value.clone());
		}

		Ok(())
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::WorkspaceSurface::WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
