//! # VSCode::WindowSurface::OutputChannel::Dispose: dispose the channel
//!
//! ## Contract
//!
//! - `Struct::dispose()`: forwards `output:dispose` with the channel name.
//!
//! ## Limits
//!
//! - A no-op without a transport.

impl WindowSurfaceOutputChannel {

	/// Dispose the output channel
	pub fn dispose(&self) {
		self.Notify(
			"output:dispose",

			serde_json::json!({ "channel": self.name }),
		);
	}
}

use crate::API::VSCode::WindowSurface::OutputChannel::WindowSurfaceOutputChannel;
