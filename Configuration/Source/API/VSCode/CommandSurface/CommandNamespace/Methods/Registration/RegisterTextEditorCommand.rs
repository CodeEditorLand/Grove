//! # VSCode::CommandSurface::CommandNamespace::Methods::Registration::RegisterTextEditorCommand: Register an editor command and forward it to Mountain when wired
//!
//! ## Contract
//!
//! - Register an editor command and forward it to Mountain when wired.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register an editor command and forward it to Mountain when wired.
	pub fn RegisterTextEditorCommand(
		&self,

		command_id:String,

		callback:CommandCallback,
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
	collections::HashMap,
	fmt,
	sync::{Arc, RwLock},
};

use serde_json;

use crate::{
	API::VSCode::CommandSurface::CommandNamespace::{
		Contract::{
			Command::Struct as Command,
			CommandCallback::Type as CommandCallback,
		},
		Struct,
	},
	Transport::Strategy::Transport::Enum as Transport,
};
