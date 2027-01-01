//! # VSCode::WindowSurface::OutputChannel::Append: append a string
//!
//! ## Contract
//!
//! - `Struct::append(<Value>)`: logs locally and forwards `output:append`.
//!
//! ## Limits
//!
//! - Serialization failures are discarded.

impl WindowSurfaceOutputChannel {
	/// Append a string to the channel: logs locally and forwards
	/// `output:append`.
	pub fn append(&self, value: &str) {
		dev_log!("output", "[{}] {}", self.name, value);

		self.Notify(
			"output:append",
			serde_json::json!({ "channel": self.name, "line": value }),
		);
	}
}

use crate::{
	API::VSCode::WindowSurface::OutputChannel::WindowSurfaceOutputChannel,
	dev_log,
};
