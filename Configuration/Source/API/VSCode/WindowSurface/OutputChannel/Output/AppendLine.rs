//! # VSCode::WindowSurface::OutputChannel::AppendLine: append a line
//!
//! ## Contract
//!
//! - `Struct::AppendLine(<Line>)`: logs locally and forwards `output:append`.
//!
//! ## Limits
//!
//! - Serialization failures are discarded.

impl WindowSurfaceOutputChannel {
	/// Append a line to the channel: logs locally and forwards `output:append`.
	pub fn AppendLine(&self, line: &str) {
		dev_log!("output", "[{}] {}", self.name, line);

		self.Notify(
			"output:append",
			serde_json::json!({ "channel": self.name, "line": line }),
		);
	}
}

use crate::{
	API::VSCode::WindowSurface::OutputChannel::WindowSurfaceOutputChannel,
	dev_log,
};
