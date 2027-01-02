//! # VSCode::CommandSurface::CommandNamespace::Methods::Registration::RegisterHostCommand: register a command whose implementation lives in the host bridge's extension guest
//!
//! ## Contract
//!
//! - register a command whose implementation lives in the host bridge's
//!   extension guest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceCommandNamespace {
	/// Register a command whose implementation lives in the host bridge's
	/// extension guest.
	///
	/// The local callback refuses execution so a direct call through this
	/// namespace cannot silently return `null`; `APIBridge` routes registered
	/// commands to the owning extension's guest before consulting this
	/// registry. The registration notification still reaches Mountain.
	pub fn RegisterHostCommand(
		&self,

		command_id: String,
	) -> Result<Command, String> {
		self.InsertHostCommand(command_id, "commands:registerCommand")
	}
}

use std::{
	fmt,
	sync::{Arc, RwLock},
};

use serde_json;

use crate::{
	API::VSCode::CommandSurface::CommandNamespace::{
		CommandSurfaceCommandNamespace,
		Contract::Command::ContractCommandRow as Command,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
