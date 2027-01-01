//! # VSCode::CommandSurface::CommandNamespace::Methods::Registration::RegisterTextEditorCommand: Register an editor command and forward it to Mountain when wired
//!
//! ## Contract
//!
//! - Register an editor command and forward it to Mountain when wired.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceCommandNamespace {
	/// Register an editor command and forward it to Mountain when wired.
	pub fn RegisterTextEditorCommand(
		&self,

		command_id: String,

		callback: CommandCallback,
	) -> Result<Command, String> {
		let Command = self.Insert(command_id.clone(), callback)?;

		self.Notify(
			"commands:registerTextEditorCommand",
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
