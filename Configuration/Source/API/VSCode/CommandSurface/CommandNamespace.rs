//! # VSCode::CommandSurface::CommandNamespace: the `vscode.commands` surface
//!
//! ## Contract
//!
//! - `Methods::Construction::New::new() -> Self`: builds a namespace with no
//!   transport; `NewWithTransport(<Transport>) -> Self` wires one.
//! - `Methods::Registration::RegisterCommand(<ID>, <Callback>) ->
//!   Result<Command, String>`: stores the callback in the namespace's shared
//!   local registry under the id and returns a `Command` handle; forwards
//!   `commands.registerCommand` when a transport is wired.
//! - `Methods::Registration::RegisterTextEditorCommand(<ID>, <Callback>) ->
//!   Result<Command, String>`: the same for editor commands, forwarding
//!   `commands.registerTextEditorCommand`.
//! - `Methods::Registration::RegisterHostCommand(<ID>) -> Result<Command,
//!   String>` and `RegisterHostTextEditorCommand(<ID>) -> Result<Command,
//!   String>`: insert a host-routed command marker (whose local callback
//!   returns an explicit error instead of `null`) and forward the matching
//!   registration notification. `APIBridge` routes these commands to the owning
//!   extension's guest before consulting this registry.
//! - `Methods::Registry::GetCommands() -> Vec<String>`: returns the locally
//!   registered command ids sorted by id.
//! - `Methods::Registry::UnregisterCommand(<ID>) -> bool`: removes a local
//!   command and forwards `commands:unregisterCommand` when it was present.
//! - `Methods::Execution::ExecuteCommand<<T>>(<ID>, <Args>) -> Result<T,
//!   String>`: runs a locally registered callback first and deserializes its
//!   JSON result as `T`; otherwise sends `commands:execute` to Mountain and
//!   deserializes the response as `T`.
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
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Contract`: `Command`, `CommandCallback`.
//! - `Debug`: the `Debug` impl.
//! - `Methods`: `Construction`, `Execution`, `Registration`, `Registry`.
//! - `Test`: the command tests.

pub mod Contract;

pub mod Debug;

pub mod Methods;

#[cfg(test)]
mod Test;

/// Commands namespace
#[derive(Clone)]
pub struct CommandSurfaceCommandNamespace {

	/// Optional transport to Mountain for command forwarding.
	pub(in crate::API::VSCode::CommandSurface::CommandNamespace) transport:
		Option<Arc<Transport>>,

	/// Locally registered command callbacks shared by clones.
	pub(in crate::API::VSCode::CommandSurface::CommandNamespace) commands:
		Arc<BBTreeMap<String, Arc<CommandCallback>>>,
}

use std::{fmt, sync::Arc};

use bbtree::BBTreeMap;

use serde_json;

use crate::{
	API::VSCode::CommandSurface::CommandNamespace::Contract::{
		Command::ContractCommandRow as Command,
		CommandCallback::ContractCommandCallback as CommandCallback,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
