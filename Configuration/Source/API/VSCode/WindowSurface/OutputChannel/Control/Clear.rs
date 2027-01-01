//! # VSCode::WindowSurface::OutputChannel::Clear: clear the channel
//!
//! ## Contract
//!
//! - `Struct::clear()`: forwards `output:clear` with the channel name.
//!
//! ## Limits
//!
//! - A no-op without a transport.

impl WindowSurfaceOutputChannel {

	/// Clear the output channel
	pub fn clear(&self) {
		self.Notify(
			"output:clear",

			serde_json::json!({ "channel": self.name }),
		);
	}
}

use crate::API::VSCode::WindowSurface::OutputChannel::WindowSurfaceOutputChannel;
