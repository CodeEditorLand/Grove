//! # VSCode::CommandSurface::CommandNamespace::Methods::Registry::UnregisterCommand: Remove a locally registered command and forward the unregistration
//!
//! ## Contract
//!
//! - Remove a locally registered command and forward the unregistration.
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
	/// Remove a locally registered command and forward the unregistration.
	pub fn UnregisterCommand(&self, command_id:&str) -> bool {
		let removed = self
			.commands
			.write()
			.map(|mut Commands| Commands.remove(command_id).is_some())
			.unwrap_or(false);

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
