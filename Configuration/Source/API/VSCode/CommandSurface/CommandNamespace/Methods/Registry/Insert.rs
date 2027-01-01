//! # VSCode::CommandSurface::CommandNamespace::Methods::Registry::Insert: Insert a command into the local registry without notifying Mountain
//!
//! ## Contract
//!
//! - Insert a command into the local registry without notifying Mountain.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceCommandNamespace {
	/// Insert a command into the local registry without notifying Mountain.
	pub(in crate::API::VSCode::CommandSurface::CommandNamespace) fn Insert(
		&self,

		command_id: String,

		callback: CommandCallback,
	) -> Result<Command, String> {
		self.commands.insert(command_id.clone(), Arc::from(callback)).map_err(
			|_| "Command registry could not store command".to_string(),
		)?;

		Ok(Command { id: command_id })
	}
}

use std::{fmt, sync::Arc};

use serde_json;

use crate::{
	API::VSCode::CommandSurface::CommandNamespace::{
		CommandSurfaceCommandNamespace,
		Contract::{
			Command::ContractCommandRow as Command,
			CommandCallback::ContractCommandCallback as CommandCallback,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
