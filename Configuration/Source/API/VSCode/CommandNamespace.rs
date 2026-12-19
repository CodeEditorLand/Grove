//! # VSCode::CommandNamespace: the `vscode.commands` surface
//!
//! ## Contract
//!
//! - `CommandNamespace::new() -> Self`: builds a namespace with no transport;
//!   `NewWithTransport(<Transport>) -> Self` wires one.
//! - `RegisterCommand(<Id>, <Callback>) -> Result<Command, String>`: returns a
//!   `Command` handle for the id and discards the callback.
//! - `ExecuteCommand<<T>>(<Id>, <Args>) -> Result<T, String>`: sends
//!   `commands:execute` to Mountain and deserializes the response as `T`.
//! - `MUST` fail `ExecuteCommand` when no transport is wired, without
//!   pretending the command reached the editor.
//! - Refuses a missing transport, a serialisation or transport failure, or an
//!   undeserializable response when the call returns an error (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - `RegisterCommand` keeps no callback and registers nothing in Mountain;
//!   only `ExecuteCommand` crosses the transport.

use std::sync::Arc;

use serde_json;

use crate::Transport::Strategy::Transport;

/// Commands namespace
#[derive(Debug, Clone)]
pub struct CommandNamespace {
	/// Optional transport to Mountain for command forwarding.
	transport:Option<Arc<Transport>>,
}

impl CommandNamespace {
	/// Create a new CommandNamespace instance
	pub fn new() -> Self { Self { transport:None } }

	/// Create a CommandNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self { transport:Some(transport) }
	}

	/// Return a command handle for `command_id`; `_callback` is ignored.
	pub fn RegisterCommand(
		&self,

		command_id:String,

		_callback:CommandCallback,
	) -> Result<Command, String> {
		Ok(Command { id:command_id.clone() })
	}

	/// Execute a command by forwarding `commands:execute` to Mountain.
	/// When no transport is wired, returns an error so callers can fall back.
	pub async fn ExecuteCommand<T:serde::de::DeserializeOwned>(
		&self,

		command_id:String,

		args:Vec<serde_json::Value>,
	) -> Result<T, String> {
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

/// Command callback type
pub type CommandCallback = Box<
	dyn Fn(Vec<serde_json::Value>) -> Result<serde_json::Value, String>
		+ Send
		+ Sync,
>;

/// Command representation
#[derive(Debug, Clone)]
pub struct Command {
	/// The unique identifier of the command
	pub id:String,
}
