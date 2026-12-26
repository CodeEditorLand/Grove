//! # VSCode::CommandSurface::CommandNamespace::Debug: debug formatting
//!
//! ## Contract
//!
//! - `Debug` prints the transport and the local command count.
//!
//! ## Limits
//!
//! - Does not print callbacks.

impl fmt::Debug for Struct {

	fn fmt(&self, f:&mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("CommandNamespace")
			.field("transport", &self.transport)
			.field(
				"commands",

				&self
					.commands
					.read()
					.map(|Commands| Commands.len())
					.unwrap_or(0),
			)
			.finish()
	}
}

use std::fmt;

use super::Struct;
