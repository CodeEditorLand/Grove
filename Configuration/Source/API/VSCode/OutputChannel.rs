//! # VSCode::OutputChannel: one named log sink
//!
//! ## Contract
//!
//! - `new(<Name>) -> Self` / `NewWithTransport(<Name>, <Transport>) -> Self`:
//!   build a named channel, optionally wired to a transport.
//! - `AppendLine(<Line>)` and `append(<Value>)`: write the prefixed line to the
//!   local dev log (`output` tag).
//! - `show()`, `hide()` and `dispose()`: send `output:show`, `output:hide` and
//!   `output:dispose` with the channel name over the transport when one is
//!   wired; otherwise they are no-ops.
//! - `MUST NOT` block on the transport: each notification is spawned as a
//!   background task.
//!
//! ## Limits
//!
//! - Does not send appended lines to Mountain; `AppendLine` and `append` only
//!   log locally.
//! - Does not track channel state or delivery; serialization failures are
//!   discarded.

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport, dev_log};

/// A named output channel that logs locally and forwards show/hide/dispose to
/// Mountain.
#[derive(Debug, Clone)]
pub struct OutputChannel {
	/// The name of the output channel
	name:String,

	/// Transport for forwarding show/hide/dispose notifications to Mountain
	transport:Option<Arc<Transport>>,
}

impl OutputChannel {
	/// Create a new output channel
	///
	/// # Arguments
	///
	/// * `name` - The name of the output channel
	pub fn new(name:String) -> Self { Self { name, transport:None } }

	/// Create a new output channel with a transport for notification forwarding
	pub fn NewWithTransport(name:String, transport:Arc<Transport>) -> Self {
		Self { name, transport:Some(transport) }
	}

	/// Append a line to the channel (local dev log only).
	pub fn AppendLine(&self, line:&str) {
		dev_log!("output", "[{}] {}", self.name, line);
	}

	/// Append a string to the channel (local dev log only).
	pub fn append(&self, value:&str) {
		dev_log!("output", "[{}] {}", self.name, value);
	}

	/// Show the output channel
	pub fn show(&self) {
		match &self.transport {
			Some(t) => {
				let msg = serde_json::json!({"method":"output:show","parameters":{"channel":self.name}});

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
	}

	/// Hide the output channel
	pub fn hide(&self) {
		match &self.transport {
			Some(t) => {
				let msg = serde_json::json!({"method":"output:hide","parameters":{"channel":self.name}});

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
	}

	/// Dispose the output channel
	pub fn dispose(&self) {
		match &self.transport {
			Some(t) => {
				let msg = serde_json::json!({"method":"output:dispose","parameters":{"channel":self.name}});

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
	}
}
