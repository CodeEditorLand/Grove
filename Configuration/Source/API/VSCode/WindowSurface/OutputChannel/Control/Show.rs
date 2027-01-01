//! # VSCode::WindowSurface::OutputChannel::Show: show the channel
//!
//! ## Contract
//!
//! - `Struct::show()`: forwards `output:show` with the channel name.
//!
//! ## Limits
//!
//! - A no-op without a transport.

impl WindowSurfaceOutputChannel {

	/// Show the output channel
	pub fn show(&self) {
		self.Notify("output:show", serde_json::json!({ "channel": self.name }));
	}
}

use crate::API::VSCode::WindowSurface::OutputChannel::WindowSurfaceOutputChannel;
