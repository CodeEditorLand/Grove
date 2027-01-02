//! # VSCode::CommandSurface::CommandNamespace::Methods::Execution::ExecuteCommand: execute a command: runs a locally registered callback when one exists, otherwise forwards `commands:execute` to Mountain
//!
//! ## Contract
//!
//! - execute a command: runs a locally registered callback when one exists,
//!   otherwise forwards `commands:execute` to Mountain.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceCommandNamespace {
	/// Execute a command: runs a locally registered callback when one exists,
	/// otherwise forwards `commands:execute` to Mountain.
	/// When neither is available, returns an error so callers can fall back.
	pub async fn ExecuteCommand<T: serde::de::DeserializeOwned>(
		&self,

		command_id: String,

		args: Vec<serde_json::Value>,
	) -> Result<T, String> {
		if let Some(Callback) = self.commands.get_cloned(&command_id) {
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

use std::{fmt, sync::Arc};

use serde_json;

use crate::{
	API::VSCode::CommandSurface::CommandNamespace::{
		CommandSurfaceCommandNamespace,
		Contract::Command::ContractCommandRow as Command,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
