//! # VSCode::WindowSurface::OutputChannel::Hide: hide the channel
//!
//! ## Contract
//!
//! - `Struct::hide()`: forwards `output:hide` with the channel name.
//!
//! ## Limits
//!
//! - A no-op without a transport.

use crate::API::VSCode::WindowSurface::OutputChannel::Struct;

impl Struct {
	/// Hide the output channel
	pub fn hide(&self) {
		self.Notify("output:hide", serde_json::json!({ "channel": self.name }));
	}
}
