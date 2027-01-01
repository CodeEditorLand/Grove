//! # VSCode::CommandSurface::CommandNamespace::Methods::Registry::UnregisterCommand: Remove a locally registered command and forward the unregistration
//!
//! ## Contract
//!
//! - Remove a locally registered command and forward the unregistration.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceCommandNamespace {

	/// Remove a locally registered command and forward the unregistration.
	pub fn UnregisterCommand(&self, command_id:&str) -> bool {
		let removed = self.commands.remove(command_id).is_some();

		if removed {
			self.Notify(
				"commands:unregisterCommand",

				serde_json::json!({
					"extension_id": "grove-extension",
					"id": command_id,
				}),
			);
		}

		removed
	}
}

use std::{fmt, sync::Arc};

use serde_json;

use crate::{
	API::VSCode::CommandSurface::CommandNamespace::{
		Contract::Command::ContractCommandRow as Command,
		CommandSurfaceCommandNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
