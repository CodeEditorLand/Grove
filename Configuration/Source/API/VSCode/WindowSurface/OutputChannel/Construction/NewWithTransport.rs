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

use std::sync::Arc;

use crate::API::VSCode::WindowSurface::OutputChannel::Struct;

use crate::Transport::Strategy::Transport::Enum as Transport;

impl Struct {
	/// Create a new output channel with a transport for notification forwarding
	pub fn NewWithTransport(name:String, transport:Arc<Transport>) -> Self {
		Self { name, transport:Some(transport) }
	}
}
