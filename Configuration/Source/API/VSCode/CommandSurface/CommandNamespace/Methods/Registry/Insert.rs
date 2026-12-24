//! # VSCode::CommandSurface::CommandNamespace::Methods::Registry::Insert: Insert a command into the local registry without notifying Mountain
//!
//! ## Contract
//!
//! - Insert a command into the local registry without notifying Mountain.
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
	/// Insert a command into the local registry without notifying Mountain.
	pub(in crate::API::VSCode::CommandSurface::CommandNamespace) fn Insert(
		&self,

		command_id:String,

		callback:CommandCallback,
	) -> Result<Command, String> {
		let mut Commands = self
			.commands
			.write()
			.map_err(|_| "Command registry poisoned".to_string())?;

		let _ = Commands.insert(command_id.clone(), Arc::from(callback));

		Ok(Command { id:command_id })
	}
}
