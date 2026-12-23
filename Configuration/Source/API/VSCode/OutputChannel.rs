//! # VSCode::OutputChannel: one named log sink
//!
//! ## Contract
//!
//! - `new(<Name>) -> Self` / `NewWithTransport(<Name>, <Transport>) -> Self`:
//!   build a named channel, optionally wired to a transport.
//! - `AppendLine(<Line>)` and `append(<Value>)`: write the prefixed line to the
//!   local dev log (`output` tag) and forward `output:append` with the channel
//!   name and line over the transport when one is wired.
//! - `show()`, `hide()`, `clear()` and `dispose()`: send `output:show`,
//!   `output:hide`, `output:clear` and `output:dispose` with the channel name
//!   over the transport when one is wired; otherwise they are no-ops.
//! - `MUST NOT` block on the transport: each notification is spawned as a
//!   background task.
//!
//! ## Limits
//!
//! - Does not track channel state or delivery; serialization failures are
//!   discarded.

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport, dev_log};

/// A named output channel that logs locally and forwards append/show/hide/
/// dispose to Mountain.
#[derive(Debug, Clone)]
pub struct OutputChannel {
	/// The name of the output channel
	name:String,

	/// Transport for forwarding notifications to Mountain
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

	/// Send one `SendNoResponse` JSON notification for this channel when a
	/// transport is wired; serialization failures are discarded.
	fn Notify(&self, method:&str, parameters:serde_json::Value) {
		let Some(t) = &self.transport else {
			return;
		};

		let msg =
			serde_json::json!({ "method": method, "parameters": parameters });

		let Ok(bytes) = serde_json::to_vec(&msg) else {
			return;
		};

		let t = Arc::clone(t);

		tokio::spawn(async move {
			let _ = t.SendNoResponse(&bytes).await;
		});
	}

	/// Append a line to the channel: logs locally and forwards `output:append`.
	pub fn AppendLine(&self, line:&str) {
		dev_log!("output", "[{}] {}", self.name, line);

		self.Notify(
			"output:append",
			serde_json::json!({ "channel": self.name, "line": line }),
		);
	}

	/// Append a string to the channel: logs locally and forwards
	/// `output:append`.
	pub fn append(&self, value:&str) {
		dev_log!("output", "[{}] {}", self.name, value);

		self.Notify(
			"output:append",
			serde_json::json!({ "channel": self.name, "line": value }),
		);
	}

	/// Show the output channel
	pub fn show(&self) {
		self.Notify("output:show", serde_json::json!({ "channel": self.name }));
	}

	/// Hide the output channel
	pub fn hide(&self) {
		self.Notify("output:hide", serde_json::json!({ "channel": self.name }));
	}

	/// Clear the output channel
	pub fn clear(&self) {
		self.Notify(
			"output:clear",
			serde_json::json!({ "channel": self.name }),
		);
	}

	/// Dispose the output channel
	pub fn dispose(&self) {
		self.Notify(
			"output:dispose",
			serde_json::json!({ "channel": self.name }),
		);
	}
}
