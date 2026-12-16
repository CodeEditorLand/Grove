//! # VSCode::Window: the `vscode.window` surface
//!
//! ## What this is
//!
//! Output channels, messages and panels, forwarded to Mountain through the
//! transport the namespace was built with.
//!
//! ## What it refuses
//!
//! - A hard dependency on Mountain: the transport is optional, so the namespace
//!   can be constructed in a host that has nowhere to forward to, and the call
//!   is not silently rerouted somewhere else.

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
	pub fn new_with_transport(transport:Arc<Transport>) -> Self {
		Self { transport:Some(transport) }
	}

	/// Show an information message
	pub async fn show_information_message(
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
							let _ = t.send_no_response(&bytes).await;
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
	pub async fn show_warning_message(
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
							let _ = t.send_no_response(&bytes).await;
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
	pub async fn show_error_message(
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
							let _ = t.send_no_response(&bytes).await;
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
	pub fn create_output_channel(&self, name:String) -> OutputChannel {
		match &self.transport {
			Some(t) => OutputChannel::new_with_transport(name, Arc::clone(t)),

			None => OutputChannel::new(name),
		}
	}
}
