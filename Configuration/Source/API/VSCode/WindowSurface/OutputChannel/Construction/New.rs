//! # VSCode::WindowSurface::OutputChannel::New: a local output channel
//!
//! ## Contract
//!
//! - `Struct::new(<Name>) -> Self`: builds a named channel with no transport.
//!
//! ## Limits
//!
//! - Does not forward notifications.

impl WindowSurfaceOutputChannel {
	/// Create a new output channel
	///
	/// # Arguments
	///
	/// * `name` - The name of the output channel
	pub fn new(name: String) -> Self { Self { name, transport: None } }
}

use crate::API::VSCode::WindowSurface::OutputChannel::WindowSurfaceOutputChannel;
