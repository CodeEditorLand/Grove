//! # VSCode::WorkspaceConfiguration: one settings section
//!
//! ## Contract
//!
//! - `new(<Section>) -> Self` / `NewWithTransport(<Section>, <Transport>) ->
//!   Self`: build a configuration handle for an optional section name.
//! - `get<<T>>(<Key>) -> Result<T, String>`: always returns
//!   `Err("Configuration not implemented")`.
//! - `has(<Key>) -> bool`: always returns `false`.
//! - `GetAsync<<T>>(<Key>) -> Result<T, String>`: sends `configuration:get`
//!   with the key and section and deserializes the response as `T`.
//! - `update(<Key>, <Value>) -> Result<(), String>`: sends
//!   `configuration:update` as a fire-and-forget `SendNoResponse` notification
//!   and returns `Ok(())`.
//! - `MUST` return an error from `GetAsync` and `update` when no transport is
//!   wired (mechanism: `G!` with `Let_Some`).
//!
//! ## Limits
//!
//! - `get` and `has` are stubs and never consult the transport or
//!   configuration.
//! - `update` does not wait for Mountain to apply the change and discards
//!   transport errors after spawning.
//! - Section is optional; `None` is sent as `null` in the payload.

use std::sync::Arc;

use serde_json;

use crate::Transport::Strategy::Transport;

/// Workspace configuration
#[derive(Debug, Clone)]
pub struct WorkspaceConfiguration {
	/// The configuration section name
	section:Option<String>,

	/// Optional transport to Mountain for live configuration calls.
	transport:Option<Arc<Transport>>,
}

impl WorkspaceConfiguration {
	/// Create a new workspace configuration
	///
	/// # Arguments
	///
	/// * `section` - Optional section name to retrieve
	pub fn new(section:Option<String>) -> Self {
		Self { section, transport:None }
	}

	/// Create a workspace configuration wired to a Mountain transport.
	///
	/// # Arguments
	///
	/// * `section` - Optional section name to retrieve
	/// * `transport` - Active Mountain transport
	pub fn NewWithTransport(
		section:Option<String>,

		transport:Arc<Transport>,
	) -> Self {
		Self { section, transport:Some(transport) }
	}

	/// Get a configuration value (sync stub - returns Err; use
	/// `GetAsync` when a transport is available).
	pub fn get<T:serde::de::DeserializeOwned>(
		&self,

		_key:String,
	) -> Result<T, String> {
		Err("Configuration not implemented".to_string())
	}

	/// Get a configuration value via Mountain `configuration:get`; returns an
	/// error on missing transport, serialization, transport or deserialization
	/// failure.
	pub async fn GetAsync<T:serde::de::DeserializeOwned>(
		&self,

		key:String,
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

	/// Check if a key exists; always returns `false` without consulting the
	/// transport.
	pub fn has(&self, _key:String) -> bool { false }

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

		let t2 = Arc::clone(t);

		tokio::spawn(async move {
			let _ = t2.SendNoResponse(&bytes).await;
		});

		Ok(())
	}
}
