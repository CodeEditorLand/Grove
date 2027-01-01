//! # VSCode::WindowSurface::OutputChannel::Hide: hide the channel
//!
//! ## Contract
//!
//! - `Struct::hide()`: forwards `output:hide` with the channel name.
//!
//! ## Limits
//!
//! - A no-op without a transport.

impl WindowSurfaceOutputChannel {

	/// Hide the output channel
	pub fn hide(&self) {
		self.Notify("output:hide", serde_json::json!({ "channel": self.name }));
	}
}

use crate::API::VSCode::WindowSurface::OutputChannel::WindowSurfaceOutputChannel;
