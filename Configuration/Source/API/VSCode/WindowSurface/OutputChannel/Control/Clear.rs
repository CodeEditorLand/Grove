//! # VSCode::WindowSurface::OutputChannel::Clear: clear the channel
//!
//! ## Contract
//!
//! - `Struct::clear()`: forwards `output:clear` with the channel name.
//!
//! ## Limits
//!
//! - A no-op without a transport.

use crate::API::VSCode::WindowSurface::OutputChannel::Struct;

impl Struct {
	/// Clear the output channel
	pub fn clear(&self) {
		self.Notify(
			"output:clear",
			serde_json::json!({ "channel": self.name }),
		);
	}
}
