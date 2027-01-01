//! # VSCode::CommandSurface::CommandNamespace::Methods::Registration::RegisterCommand: Register `command_id` in the local registry with `callback`
//!
//! ## Contract
//!
//! - Register `command_id` in the local registry with `callback`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceCommandNamespace {
	/// Register `command_id` in the local registry with `callback`.
	pub fn RegisterCommand(
		&self,

		command_id: String,

		callback: CommandCallback,
	) -> Result<Command, String> {
		let Command = self.Insert(command_id.clone(), callback)?;

		self.Notify(
			"commands:registerCommand",
			serde_json::json!({
				"extension_id": "grove-extension",
				"id": command_id,
			}),
		);

		Ok(Command)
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
		Contract::{
			Command::ContractCommandRow as Command,
			CommandCallback::ContractCommandCallback as CommandCallback,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
