//! # VSCode::CommandSurface::CommandNamespace::Methods::Execution::ExecuteCommand: Execute a command: runs a locally registered callback when one exists,
//!
//! ## Contract
//!
//! - Execute a command: runs a locally registered callback when one exists,.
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
	/// Execute a command: runs a locally registered callback when one exists,
	/// otherwise forwards `commands:execute` to Mountain.
	/// When neither is available, returns an error so callers can fall back.
	pub async fn ExecuteCommand<T:serde::de::DeserializeOwned>(
		&self,

		command_id:String,

		args:Vec<serde_json::Value>,
	) -> Result<T, String> {
		if let Some(Callback) = self
			.commands
			.read()
			.ok()
			.and_then(|Commands| Commands.get(&command_id).cloned())
		{
			return serde_json::from_value::<T>(Callback(args)?).map_err(|e| {
				format!(
					"Command '{}' result does not deserialize: {}",
					command_id, e
				)
			});
		}

		let transport = G!(Let_Some(&self.transport, transport, {
			return Err(format!(
				"No transport - cannot execute command: {}",
				command_id
			));
		}));

		let payload = G!(serde_json::to_vec(&serde_json::json!({
			"method": "commands:execute",
			"parameters": [command_id, args],
		}))
		|> Context("serialise"))?;

		let response = G!(transport.send(&payload).await
			|> Context("transport"))?;

		G!(serde_json::from_slice::<T>(&response)
			|> Context("deserialise"))
	}
}
