//! # VSCode::CommandSurface::CommandNamespace::Methods::Registration::RegisterCommand: Register `command_id` in the local registry with `callback`
//!
//! ## Contract
//!
//! - Register `command_id` in the local registry with `callback`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::CommandSurface::CommandNamespace::Struct;

use crate::API::VSCode::CommandSurface::CommandNamespace::Contract::Command::Struct as Command;
use crate::API::VSCode::CommandSurface::CommandNamespace::Contract::CommandCallback::Type as CommandCallback;

use std::{
	collections::HashMap,
	fmt,
	sync::{Arc, RwLock},
};

use serde_json;

use crate::Transport::Strategy::Transport::Enum as Transport;

impl Struct {
	/// Register `command_id` in the local registry with `callback`.
	pub fn RegisterCommand(
		&self,

		command_id:String,

		callback:CommandCallback,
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
