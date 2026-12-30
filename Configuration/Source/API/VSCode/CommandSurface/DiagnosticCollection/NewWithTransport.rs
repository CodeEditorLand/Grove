//! # VSCode::CommandSurface::DiagnosticCollection::NewWithTransport: a wired collection
//!
//! ## Contract
//!
//! - `Struct::NewWithTransport(<Name>, <Transport>) -> Self`: builds a
//!   collection wired to a Mountain transport.
//!
//! ## Limits
//!
//! - Does not connect the transport.

impl Struct {

	/// Create a new diagnostic collection wired to a Mountain transport.
	/// set/delete/clear/dispose calls are forwarded via `SendNoResponse`.
	pub fn NewWithTransport(
		name:Option<String>,

		transport:Arc<Transport>,
	) -> Self {
		Self { name, transport:Some(transport) }
	}
}

use std::sync::Arc;

use super::Struct;

use crate::Transport::Strategy::Transport::Enum as Transport;
