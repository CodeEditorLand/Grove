//! # VSCode::WindowSurface::OutputChannel::NewWithTransport: a wired channel
//!
//! ## Contract
//!
//! - `Struct::NewWithTransport(<Name>, <Transport>) -> Self`: builds a named
//!   channel wired to a transport.
//!
//! ## Limits
//!
//! - Does not connect the transport.

impl WindowSurfaceOutputChannel {
	/// Create a new output channel with a transport for notification forwarding
	pub fn NewWithTransport(name: String, transport: Arc<Transport>) -> Self {
		Self { name, transport: Some(transport) }
	}
}

use std::sync::Arc;

use crate::{
	API::VSCode::WindowSurface::OutputChannel::WindowSurfaceOutputChannel,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
