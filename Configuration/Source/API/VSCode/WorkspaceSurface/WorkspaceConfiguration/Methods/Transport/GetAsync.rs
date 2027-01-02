//! # VSCode::WorkspaceSurface::WorkspaceConfiguration::Methods::Transport::GetAsync: get a configuration value via Mountain `configuration:get`; returns an error on missing transport, serialization, transport or deserialization failure
//!
//! ## Contract
//!
//! - get a configuration value via Mountain `configuration:get`; returns an
//!   error on missing transport, serialization, transport or deserialization
//!   failure.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspaceConfiguration {
	/// Get a configuration value via Mountain `configuration:get`; returns an
	/// error on missing transport, serialization, transport or deserialization
	/// failure.
	pub async fn GetAsync<T: serde::de::DeserializeOwned>(
		&self,

		key: String,
	) -> Result<T, String> {
		let t = G!(Let_Some(&self.transport, t, {
			return Err("No transport wired".to_string());
		}));

		let msg = serde_json::json!({
			"method": "configuration:get",
			"parameters": { "key": key, "section": self.section }
		});

		let bytes = G!(serde_json::to_vec(&msg) |> Text)?;

		let response = G!(t.send(&bytes).await |> Text)?;

		G!(serde_json::from_slice::<T>(&response) |> Text)
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::WorkspaceSurface::WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
