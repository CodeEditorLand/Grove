//! # VSCode::Workspace: the `vscode.workspace` surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build a
//!   namespace with an optional Mountain transport.
//! - `WorkspaceFolders() -> Vec<WorkspaceFolder>`: logs and returns an empty
//!   list without querying.
//! - `WorkspaceFoldersAsync() -> Vec<WorkspaceFolder>`: sends
//!   `workspaces:getFolders` and deserializes the response, returning an empty
//!   list on missing transport, serialization, transport or parse failure.
//! - `GetConfiguration(<Section>) -> WorkspaceConfiguration`: returns a
//!   configuration handle wired to the namespace's transport when present.
//! - `MUST` return an empty list rather than an error when a folder query fails
//!   (mechanism: `G!` default and `match` on `send`).
//!
//! ## Limits
//!
//! - `WorkspaceFolders` never reads live folders; only `WorkspaceFoldersAsync`
//!   queries Mountain.
//! - Does not cache folders and logs transport errors without surfacing them.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::{Transport::Strategy::Transport, dev_log};
use super::WorkspaceConfiguration::WorkspaceConfiguration;

/// Workspace namespace
#[derive(Debug, Clone)]
pub struct Workspace {
	/// Optional transport to Mountain for configuration calls.
	transport:Option<Arc<Transport>>,
}

impl Workspace {
	/// Create a new Workspace instance
	pub fn new() -> Self { Self { transport:None } }

	/// Create a Workspace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self { transport:Some(transport) }
	}

	/// Get workspace folders (sync).
	///
	/// Returns an empty vec when called from a synchronous context. Use
	/// `WorkspaceFoldersAsync` from an async context to retrieve live data
	/// from Mountain.
	pub fn WorkspaceFolders(&self) -> Vec<WorkspaceFolder> {
		dev_log!(
			"workspace",
			"[Workspace::WorkspaceFolders] transport wired but called \
			 synchronously"
		);

		Vec::new()
	}

	/// Get workspace folders by querying Mountain via the transport.
	///
	/// Falls back to an empty vec on any transport or parse error.
	pub async fn WorkspaceFoldersAsync(&self) -> Vec<WorkspaceFolder> {
		let t = G!(Let_Some(&self.transport, t, {
			return Vec::new();
		}));

		let msg = serde_json::json!({"method":"workspaces:getFolders","parameters":{}});

		let Ok(bytes) = serde_json::to_vec(&msg) else {
			return Vec::new();
		};

		match t.send(&bytes).await {
			Ok(response) => {
				G!(serde_json::from_slice::<Vec<WorkspaceFolder>>(&response) |> Default)
			},

			Err(e) => {
				dev_log!("workspace", "[WorkspaceFoldersAsync] error: {}", e);

				Vec::new()
			},
		}
	}

	/// Get workspace configuration
	pub fn GetConfiguration(
		&self,

		section:Option<String>,
	) -> WorkspaceConfiguration {
		match &self.transport {
			Some(t) => {
				WorkspaceConfiguration::NewWithTransport(section, Arc::clone(t))
			},

			None => WorkspaceConfiguration::new(section),
		}
	}
}

/// A workspace folder entry with URI, name and ordinal index.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceFolder {
	/// The uri of the workspace folder
	pub uri:String,

	/// The name of the workspace folder
	pub name:String,

	/// The ordinal number of the workspace folder
	pub index:u32,
}
