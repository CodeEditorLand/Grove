//! # VSCode::Window: the `vscode.window` surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build a
//!   namespace with an optional Mountain transport.
//! - `ShowInformationMessage(<Message>)`, `ShowWarningMessage(<Message>)` and
//!   `ShowErrorMessage(<Message>) -> Result<String, String>`: send
//!   `notification:show` with the severity over the transport when wired, then
//!   return `Ok("OK")`.
//! - `CreateOutputChannel(<Name>) -> OutputChannel`: returns an output channel
//!   wired to the namespace's transport when present.
//! - `ShowQuickPick(<Items>) -> Result<Option<String>, String>` and
//!   `ShowInputBox(<Prompt>) -> Result<Option<String>, String>`: forward
//!   `window:showQuickPick` / `window:showInputBox` notifications when wired
//!   and return `Ok(None)` (no UI round-trip in Grove).
//! - `ShowOpenDialog(<Options>) -> Result<Vec<String>, String>` and
//!   `ShowSaveDialog(<Options>) -> Result<Option<String>, String>`: forward
//!   `window:showOpenDialog` / `window:showSaveDialog` notifications when wired
//!   and return `Ok(Vec::new())` / `Ok(None)` (no UI round-trip in Grove).
//! - `MUST NOT` block on the transport: message notifications are spawned as
//!   background tasks.
//!
//! ## Limits
//!
//! - Never returns `Err` and never waits for a user response; the returned
//!   string is always `"OK"`.
//! - Drops the notification silently when no transport is wired, and discards
//!   serialization failures.

use std::sync::Arc;

use serde_json;

use crate::Transport::Strategy::Transport;
use super::OutputChannel::OutputChannel;

/// Window namespace
#[derive(Debug, Clone)]
pub struct Window {
	/// Transport for forwarding notifications to Mountain
	transport:Option<Arc<Transport>>,
}

impl Window {
	/// Create a new Window instance
	pub fn new() -> Self { Self { transport:None } }

	/// Create a Window instance with a transport for notification forwarding
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self { transport:Some(transport) }
	}

	/// Show an information message
	pub async fn ShowInformationMessage(
		&self,

		message:String,
	) -> Result<String, String> {
		match &self.transport {
			Some(t) => {
				let msg = serde_json::json!({"method":"notification:show","parameters":{"message":message,"severity":"info"}});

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

		Ok("OK".to_string())
	}

	/// Show a warning message
	pub async fn ShowWarningMessage(
		&self,

		message:String,
	) -> Result<String, String> {
		match &self.transport {
			Some(t) => {
				let msg = serde_json::json!({"method":"notification:show","parameters":{"message":message,"severity":"warning"}});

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

		Ok("OK".to_string())
	}

	/// Show an error message
	pub async fn ShowErrorMessage(
		&self,

		message:String,
	) -> Result<String, String> {
		match &self.transport {
			Some(t) => {
				let msg = serde_json::json!({"method":"notification:show","parameters":{"message":message,"severity":"error"}});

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

		Ok("OK".to_string())
	}

	/// Show a quick-pick list and return the selected item, or `None` when no
	/// UI round-trip is available.
	pub async fn ShowQuickPick(
		&self,

		items:Vec<String>,
	) -> Result<Option<String>, String> {
		if let Some(t) = &self.transport {
			let msg = serde_json::json!({
				"method": "window:showQuickPick",
				"parameters": { "items": items }
			});

			if let Ok(bytes) = serde_json::to_vec(&msg) {
				let t = Arc::clone(t);

				tokio::spawn(async move {
					let _ = t.SendNoResponse(&bytes).await;
				});
			}
		}

		Ok(None)
	}

	/// Show an input box and return the entered value, or `None` when no UI
	/// round-trip is available.
	pub async fn ShowInputBox(
		&self,

		prompt:String,
	) -> Result<Option<String>, String> {
		if let Some(t) = &self.transport {
			let msg = serde_json::json!({
				"method": "window:showInputBox",
				"parameters": { "prompt": prompt }
			});

			if let Ok(bytes) = serde_json::to_vec(&msg) {
				let t = Arc::clone(t);

				tokio::spawn(async move {
					let _ = t.SendNoResponse(&bytes).await;
				});
			}
		}

		Ok(None)
	}

	/// Show a save dialog and return the chosen path, or `None` when no UI
	/// round-trip is available.
	pub async fn ShowSaveDialog(
		&self,

		options:serde_json::Value,
	) -> Result<Option<String>, String> {
		if let Some(t) = &self.transport {
			let msg = serde_json::json!({
				"method": "window:showSaveDialog",
				"parameters": { "options": options }
			});

			if let Ok(bytes) = serde_json::to_vec(&msg) {
				let t = Arc::clone(t);

				tokio::spawn(async move {
					let _ = t.SendNoResponse(&bytes).await;
				});
			}
		}

		Ok(None)
	}

	/// Show an open dialog and return the chosen paths, or an empty list when
	/// no UI round-trip is available.
	pub async fn ShowOpenDialog(
		&self,

		options:serde_json::Value,
	) -> Result<Vec<String>, String> {
		if let Some(t) = &self.transport {
			let msg = serde_json::json!({
				"method": "window:showOpenDialog",
				"parameters": { "options": options }
			});

			if let Ok(bytes) = serde_json::to_vec(&msg) {
				let t = Arc::clone(t);

				tokio::spawn(async move {
					let _ = t.SendNoResponse(&bytes).await;
				});
			}
		}

		Ok(Vec::new())
	}

	/// Create and show a new output channel
	pub fn CreateOutputChannel(&self, name:String) -> OutputChannel {
		match &self.transport {
			Some(t) => OutputChannel::NewWithTransport(name, Arc::clone(t)),

			None => OutputChannel::new(name),
		}
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	#[tokio::test]
	async fn ShowQuickPickAndInputBoxReturnNoneWithoutTransport() {
		let Window = Window::new();

		assert_eq!(
			Window.ShowQuickPick(vec!["one".to_string()]).await,
			Ok(None)
		);

		assert_eq!(
			Window.ShowInputBox("Prompt".to_string()).await,
			Ok(None)
		);

		assert_eq!(
			Window.ShowSaveDialog(serde_json::json!({})).await,
			Ok(None)
		);

		assert_eq!(
			Window.ShowOpenDialog(serde_json::json!({})).await,
			Ok(Vec::new())
		);
	}
}
