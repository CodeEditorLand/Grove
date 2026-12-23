//! # VSCode::CommandNamespace: the `vscode.commands` surface
//!
//! ## Contract
//!
//! - `CommandNamespace::new() -> Self`: builds a namespace with no transport;
//!   `NewWithTransport(<Transport>) -> Self` wires one.
//! - `RegisterCommand(<ID>, <Callback>) -> Result<Command, String>`: stores the
//!   callback in the namespace's shared local registry under the id and returns
//!   a `Command` handle; forwards `commands.registerCommand` when a transport
//!   is wired.
//! - `RegisterTextEditorCommand(<ID>, <Callback>) -> Result<Command, String>`:
//!   the same for editor commands, forwarding
//!   `commands.registerTextEditorCommand`.
//! - `RegisterHostCommand(<ID>) -> Result<Command, String>` and
//!   `RegisterHostTextEditorCommand(<ID>) -> Result<Command, String>`: insert
//!   a host-routed command marker (whose local callback returns an explicit
//!   error instead of `null`) and forward the matching registration
//!   notification. `APIBridge` routes these commands to the owning extension's
//!   guest before consulting this registry.
//! - `GetCommands() -> Vec<String>`: returns the locally registered command ids
//!   sorted by id.
//! - `UnregisterCommand(<ID>) -> bool`: removes a local command and forwards
//!   `commands:unregisterCommand` when it was present.
//! - `ExecuteCommand<<T>>(<ID>, <Args>) -> Result<T, String>`: runs a locally
//!   registered callback first and deserializes its JSON result as `T`;
//!   otherwise sends `commands:execute` to Mountain and deserializes the
//!   response as `T`.
//! - `MUST` fail `ExecuteCommand` when no transport is wired and no local
//!   callback is registered, without pretending the command reached the editor.
//! - Refuses a missing transport, a serialisation or transport failure, or an
//!   undeserializable response when the call returns an error (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Registrations live in the local registry shared by clones of this
//!   namespace; Mountain receives a notification only when a transport is
//!   wired.
//! - When a command is registered both locally and in Mountain, the local
//!   callback wins and Mountain is not called.
//! - A host-routed command's marker callback is never meant to run; a direct
//!   `ExecuteCommand` through this namespace for such a command fails with an
//!   explicit error rather than silently returning `null`.

use std::{
	collections::HashMap,
	fmt,
	sync::{Arc, RwLock},
};

use serde_json;

use crate::Transport::Strategy::Transport;

/// Commands namespace
#[derive(Clone)]
pub struct CommandNamespace {
	/// Optional transport to Mountain for command forwarding.
	transport:Option<Arc<Transport>>,

	/// Locally registered command callbacks shared by clones.
	commands:Arc<RwLock<HashMap<String, Arc<CommandCallback>>>>,
}

impl fmt::Debug for CommandNamespace {
	fn fmt(&self, f:&mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("CommandNamespace")
			.field("transport", &self.transport)
			.field(
				"commands",
				&self
					.commands
					.read()
					.map(|Commands| Commands.len())
					.unwrap_or(0),
			)
			.finish()
	}
}

impl CommandNamespace {
	/// Create a new CommandNamespace instance
	pub fn new() -> Self {
		Self { commands:Arc::new(RwLock::new(HashMap::new())), transport:None }
	}

	/// Create a CommandNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			commands:Arc::new(RwLock::new(HashMap::new())),

			transport:Some(transport),
		}
	}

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

	/// Register a command whose implementation lives in the host bridge's
	/// extension guest.
	///
	/// The local callback refuses execution so a direct call through this
	/// namespace cannot silently return `null`; `APIBridge` routes registered
	/// commands to the owning extension's guest before consulting this
	/// registry. The registration notification still reaches Mountain.
	pub fn RegisterHostCommand(
		&self,

		command_id:String,
	) -> Result<Command, String> {
		self.InsertHostCommand(command_id, "commands:registerCommand")
	}

	/// Register an editor command whose implementation lives in the host
	/// bridge's extension guest.
	pub fn RegisterHostTextEditorCommand(
		&self,

		command_id:String,
	) -> Result<Command, String> {
		self.InsertHostCommand(command_id, "commands:registerTextEditorCommand")
	}

	/// Insert a host-routed command marker and forward its registration.
	fn InsertHostCommand(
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

	/// Insert a command into the local registry without notifying Mountain.
	fn Insert(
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

	/// Forward one fire-and-forget `commands.*` notification.
	fn Notify(&self, method:&str, parameters:serde_json::Value) {
		let Some(Transport) = &self.transport else {
			return;
		};

		let Message = serde_json::json!({
			"method": method,
			"parameters": parameters,
		});

		let Ok(Bytes) = serde_json::to_vec(&Message) else {
			return;
		};

		let TransportClone = Arc::clone(Transport);

		if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
			Runtime.spawn(async move {
				let _ = TransportClone.SendNoResponse(&Bytes).await;
			});
		}
	}

	/// Return the locally registered command ids, sorted.
	pub fn GetCommands(&self) -> Vec<String> {
		let mut IDs:Vec<String> = self
			.commands
			.read()
			.map(|Commands| Commands.keys().cloned().collect())
			.unwrap_or_default();

		IDs.sort();

		IDs
	}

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

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::*;

	/// A locally registered command executes its callback and deserializes
	/// the result, with no transport wired.
	#[tokio::test]
	async fn test_register_command_executes_local_callback() {
		let Commands = CommandNamespace::new();

		Commands
			.RegisterCommand(
				"math.add".to_string(),
				Box::new(|args| {
					let B = args
						.get(1)
						.and_then(serde_json::Value::as_u64)
						.unwrap_or(0);

					Ok(json!(
						args.first()
							.and_then(serde_json::Value::as_u64)
							.unwrap_or(0)
							+ B
					))
				}),
			)
			.unwrap();

		let Result:u64 = Commands
			.ExecuteCommand("math.add".to_string(), vec![json!(2), json!(3)])
			.await
			.unwrap();

		assert_eq!(Result, 5);
	}

	/// The local registry is shared across clones of the namespace.
	#[tokio::test]
	async fn test_register_command_shares_registry_across_clones() {
		let Commands = CommandNamespace::new();

		Commands
			.clone()
			.RegisterCommand(
				"echo".to_string(),
				Box::new(|args| Ok(json!(args))),
			)
			.unwrap();

		let Result:serde_json::Value = Commands
			.ExecuteCommand("echo".to_string(), vec![json!("hi")])
			.await
			.unwrap();

		assert_eq!(Result, json!(["hi"]));
	}

	/// A callback error propagates unchanged out of `ExecuteCommand`.
	#[tokio::test]
	async fn test_local_command_error_propagates() {
		let Commands = CommandNamespace::new();

		Commands
			.RegisterCommand(
				"fail".to_string(),
				Box::new(|_| Err("boom".to_string())),
			)
			.unwrap();

		let Err(Error) = Commands
			.ExecuteCommand::<serde_json::Value>("fail".to_string(), vec![])
			.await
		else {
			panic!("a failing local callback must surface an error");
		};

		assert_eq!(Error, "boom");
	}

	/// An unregistered command with no transport still fails rather than
	/// pretending it reached the editor.
	#[tokio::test]
	async fn test_unregistered_command_without_transport_errors() {
		let Commands = CommandNamespace::new();

		let Err(Error) = Commands
			.ExecuteCommand::<serde_json::Value>("missing".to_string(), vec![])
			.await
		else {
			panic!("execute without transport or callback must fail");
		};

		assert!(
			Error.contains("No transport - cannot execute command: missing")
		);
	}
}
