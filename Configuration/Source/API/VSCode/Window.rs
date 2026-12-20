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

	/// Create and show a new output channel
	pub fn CreateOutputChannel(&self, name:String) -> OutputChannel {
		match &self.transport {
			Some(t) => OutputChannel::NewWithTransport(name, Arc::clone(t)),

			None => OutputChannel::new(name),
		}
	}
}
