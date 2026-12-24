//! # VSCode::CommandSurface::CommandNamespace::Methods::Registry::InsertHostCommand: Insert a host-routed command marker and forward its registration
//!
//! ## Contract
//!
//! - Insert a host-routed command marker and forward its registration.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Insert a host-routed command marker and forward its registration.
	pub(in crate::API::VSCode::CommandSurface::CommandNamespace) fn InsertHostCommand(
		&self,

		command_id:String,

		method:&str,
	) -> Result<Command, String> {
		let ID = command_id.clone();

		let Command = self.Insert(
			command_id.clone(),
			Box::new(move |_| {
				Err::<serde_json::Value, String>(format!(
					"Command '{}' is routed through the host bridge",
					ID
				))
			}),
		)?;

		self.Notify(
			method,
			serde_json::json!({
				"extension_id": "grove-extension",
				"id": command_id,
			}),
		);

		Ok(Command)
	}
}

use crate::API::VSCode::CommandSurface::CommandNamespace::Struct;

use crate::API::VSCode::CommandSurface::CommandNamespace::Contract::Command::Struct as Command;

use std::{
	collections::HashMap,
	fmt,
	sync::{Arc, RwLock},
};

use serde_json;

use crate::Transport::Strategy::Transport::Enum as Transport;
