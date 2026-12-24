//! # VSCode::CommandSurface::CommandNamespace::Methods::Registration::RegisterHostCommand: Register a command whose implementation lives in the host bridge's
//!
//! ## Contract
//!
//! - Register a command whose implementation lives in the host bridge's.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::CommandSurface::CommandNamespace::Struct;

use crate::API::VSCode::CommandSurface::CommandNamespace::Contract::Command::Struct as Command;

use std::{
	collections::HashMap,
	fmt,
	sync::{Arc, RwLock},
};

use serde_json;

use crate::Transport::Strategy::Transport::Enum as Transport;

impl Struct {
	/// Register a command whose implementation lives in the host bridge's
	/// extension guest.
	///
	/// The local callback refuses execution so a direct call through this
	/// namespace cannot silently return `null`; `APIBridge` routes registered
	/// commands to the owning extension's guest before consulting this
	/// registry. The registration notification still reaches Mountain.
	pub fn RegisterHostCommand(
		&self,

		command_id:String,
	) -> Result<Command, String> {
		self.InsertHostCommand(command_id, "commands:registerCommand")
	}
}
