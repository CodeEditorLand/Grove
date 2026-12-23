//! # VSCode::TerminalNamespace: the `terminal` API surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build the
//!   namespace with an empty registration store and an optional transport.
//! - `CreateTerminal(<Name>, <Shell>) -> Disposable`: stores a registration
//!   under `"terminal"` with `<Name>` as selector and `<Shell>` as trigger
//!   text, forwards a `terminal.createTerminal` notification (`{extension_id,
//!   handle, name, shell}`) when a transport is wired, and returns a
//!   `Disposable` that removes it and forwards `terminal.disposeTerminal`
//!   (`{extension_id, handle}`).
//! - `RegisterTerminalProfileProvider(<ID>) -> Disposable` and
//!   `RegisterTerminalLinkProvider(<ID>) -> Disposable`: register and forward
//!   their lifecycle notifications.
//! - `ActiveTerminal()` and `Terminals()`: round-trip `terminal:activeTerminal`
//!   / `terminal:terminals`; fall back to the local terminal registry when
//!   the host has no handler or no transport is wired.
//! - `OnDidOpenTerminal`, `OnDidCloseTerminal`, `OnDidChangeActiveTerminal`,
//!   `OnDidChangeTerminalState` and `OnDidChangeTerminalShellIntegration`:
//!   register event subscriptions and forward their lifecycle notifications.
//! - `ActiveRegistrationCount() -> usize`: number of stored registrations.
//! - `MUST NOT` block the caller on the transport: notification sends are
//!   spawned and never awaited (mechanism: `tokio::spawn`).
//!
//! ## Limits
//!
//! - Does not send terminal options, environment or cwd to Mountain, only the
//!   name and shell strings; input/output and shell integration are not
//!   forwarded.
//! - Serialization failures for forwarded notifications are discarded.
//! - Local terminal records are in-memory only and are not reconciled with a
//!   host reply; process/PTY state is owned by Mountain.

use std::sync::Arc;
use std::sync::RwLock;

use serde_json;

use super::{Disposable::Disposable, ProviderStore::ProviderStore};
use crate::{Transport::Strategy::Transport, dev_log};

/// Terminal namespace - the `vscode.window.createTerminal` surface.
#[derive(Debug)]
pub struct TerminalNamespace {
	/// Active terminal registrations.
	store:Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding requests.
	transport:Option<Arc<Transport>>,

	/// Locally tracked terminals created through this namespace.
	terminals:Arc<RwLock<Vec<serde_json::Value>>>,
}

impl Clone for TerminalNamespace {
	fn clone(&self) -> Self {
		Self {
			store:Arc::clone(&self.store),

			terminals:Arc::clone(&self.terminals),

			transport:self.transport.clone(),
		}
	}
}

impl TerminalNamespace {
	/// Create a new TerminalNamespace instance (local storage only).
	pub fn new() -> Self {
		Self {
			store:Arc::new(ProviderStore::default()),

			terminals:Arc::new(RwLock::new(Vec::new())),

			transport:None,
		}
	}

	/// Create a new TerminalNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			store:Arc::new(ProviderStore::default()),

			terminals:Arc::new(RwLock::new(Vec::new())),

			transport:Some(transport),
		}
	}

	/// Returns the number of active terminal registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }

	/// Create a terminal with `Name` and `Shell`; returns a `Disposable` that
	/// removes the registration and forwards disposal.
	pub fn CreateTerminal(&self, Name:&str, Shell:&str) -> Disposable {
		let Handle = self.store.insert_with_trigger("terminal", Name, Shell);

		let TerminalID = format!("terminal-{}", uuid::Uuid::new_v4());

		let Terminal = serde_json::json!({
			"handle": Handle,
			"id": TerminalID.clone(),
			"name": Name,
			"shell": Shell,
		});

		if let Ok(mut Terminals) = self.terminals.write() {
			Terminals.push(Terminal);
		}

		dev_log!(
			"extensions",
			"[TerminalNamespace] created terminal handle={} name={}",
			Handle,
			Name
		);

		if let Some(Transport) = &self.transport {
			let Notification = serde_json::json!({
				"method": "terminal.createTerminal",
				"parameters": {
					"extension_id": "grove-extension",
					"handle": Handle,
					"name": Name,
					"shell": Shell,
				}
			});

			if let Ok(Bytes) = serde_json::to_vec(&Notification) {
				let TransportClone = Arc::clone(Transport);

				if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
					Runtime.spawn(async move {
						let _ = TransportClone.SendNoResponse(&Bytes).await;
					});
				}
			}
		}

		let Store = Arc::clone(&self.store);

		let TerminalsForDispose = Arc::clone(&self.terminals);

		let TerminalIDForDispose = TerminalID.clone();

		let TransportForDispose = self.transport.as_ref().map(Arc::clone);

		Disposable::WithCallback(Box::new(move || {
			Store.remove(Handle);

			if let Ok(mut Terminals) = TerminalsForDispose.write() {
				Terminals.retain(|Terminal| {
					Terminal
						.get("id")
						.and_then(serde_json::Value::as_str)
						.map(|ID| ID != TerminalIDForDispose.as_str())
						.unwrap_or(true)
				});
			}

			dev_log!(
				"extensions",
				"[TerminalNamespace] disposed terminal handle={}",
				Handle
			);

			if let Some(Transport) = &TransportForDispose {
				let Notification = serde_json::json!({
					"method": "terminal.disposeTerminal",
					"parameters": {
						"extension_id": "grove-extension",
						"handle": Handle,
					}
				});

				if let Ok(Bytes) = serde_json::to_vec(&Notification) {
					let TransportClone = Arc::clone(Transport);

					if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
						Runtime.spawn(async move {
							let _ = TransportClone.SendNoResponse(&Bytes).await;
						});
					}
				}
			}
		}))
	}

	/// Register a terminal profile provider for `ID`.
	pub fn RegisterTerminalProfileProvider(&self, ID:&str) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"terminalProfileProvider",
			ID,
			"",
			"terminal.registerTerminalProfileProvider",
			"terminal.unregisterTerminalProfileProvider",
			"TerminalNamespace",
			"registered terminal profile provider",
			"unregistered terminal profile provider",
		)
	}

	/// Register a terminal link provider.
	pub fn RegisterTerminalLinkProvider(&self, ID:&str) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"terminalLinkProvider",
			ID,
			"",
			"terminal.registerTerminalLinkProvider",
			"terminal.unregisterTerminalLinkProvider",
			"TerminalNamespace",
			"registered terminal link provider",
			"unregistered terminal link provider",
		)
	}

	/// Send one `terminal:*` request and parse its JSON reply.
	async fn Request(
		&self,

		Method:&str,

		Parameters:serde_json::Value,
	) -> Result<serde_json::Value, String> {
		let Some(Transport) = &self.transport else {
			return Err(format!("{} requires a transport", Method));
		};

		let Message = serde_json::json!({
			"method": Method,
			"parameters": Parameters,
		});

		let Bytes = serde_json::to_vec(&Message)
			.map_err(|e| format!("{} serialise: {}", Method, e))?;

		let Response = Transport
			.send(&Bytes)
			.await
			.map_err(|e| format!("{} send: {}", Method, e))?;

		serde_json::from_slice(&Response)
			.map_err(|e| format!("{} parse: {}", Method, e))
	}

	/// Get the active terminal.
	pub async fn ActiveTerminal(
		&self,
	) -> Result<Option<serde_json::Value>, String> {
		match self
			.Request("terminal:activeTerminal", serde_json::json!({}))
			.await
		{
			Ok(serde_json::Value::Null) => Ok(None),

			Ok(Value) => Ok(Some(Value)),

			Err(_) => Ok(self.LocalTerminals().into_iter().last()),
		}
	}

	/// Get all terminals.
	pub async fn Terminals(&self) -> Result<Vec<serde_json::Value>, String> {
		match self.Request("terminal:terminals", serde_json::json!({})).await {
			Ok(serde_json::Value::Array(Items)) => Ok(Items),

			Ok(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("terminals")
					.and_then(serde_json::Value::as_array)
					.cloned()
					.unwrap_or_default())
			},

			_ => Ok(self.LocalTerminals()),
		}
	}

	/// Snapshot the locally tracked terminals.
	pub fn LocalTerminals(&self) -> Vec<serde_json::Value> {
		self.terminals
			.read()
			.map(|Terminals| Terminals.clone())
			.unwrap_or_default()
	}

	/// Update one local terminal record by its provider handle.
	fn UpdateLocalTerminal(
		&self,
		handle:u32,
		update:impl FnOnce(&mut serde_json::Map<String, serde_json::Value>),
	) {
		let Ok(mut Terminals) = self.terminals.write() else {
			return;
		};

		if let Some(Terminal) = Terminals.iter_mut().find(|Terminal| {
			Terminal
				.get("handle")
				.and_then(serde_json::Value::as_u64)
				.map(|Value| Value == u64::from(handle))
				.unwrap_or(false)
		}) {
			if let Some(Object) = Terminal.as_object_mut() {
				update(Object);
			}
		}
	}

	/// Send text to a terminal handle, updating local state and forwarding
	/// `terminal:sendText` when a transport is wired.
	pub async fn SendText(&self, handle:u32, text:&str) -> Result<(), String> {
		let Text = text.to_string();

		self.UpdateLocalTerminal(handle, |Object| {
			let _ = Object.insert(
				"lastText".to_string(),
				serde_json::json!(Text),
			);
		});

		if self.transport.is_some() {
			self.Request(
				"terminal:sendText",
				serde_json::json!([handle, text]),
			)
			.await?;
		}

		Ok(())
	}

	/// Show a terminal handle, updating local state and forwarding
	/// `terminal:show` when a transport is wired.
	pub async fn Show(
		&self,
		handle:u32,
		preserve_focus:bool,
	) -> Result<(), String> {
		self.UpdateLocalTerminal(handle, |Object| {
			let _ = Object.insert("visible".to_string(), serde_json::json!(true));
		});

		if self.transport.is_some() {
			self.Request(
				"terminal:show",
				serde_json::json!([handle, preserve_focus]),
			)
			.await?;
		}

		Ok(())
	}

	/// Hide a terminal handle, updating local state and forwarding
	/// `terminal:hide` when a transport is wired.
	pub async fn Hide(&self, handle:u32) -> Result<(), String> {
		self.UpdateLocalTerminal(handle, |Object| {
			let _ = Object.insert("visible".to_string(), serde_json::json!(false));
		});

		if self.transport.is_some() {
			self.Request("terminal:hide", serde_json::json!([handle]))
				.await?;
		}

		Ok(())
	}

	/// Register one `terminal.<event>` subscription.
	fn Subscribe(&self, Event:&str) -> Disposable {
		let Method = format!("terminal.{}", Event);

		super::Registration::Register(
			&self.store,
			&self.transport,
			"terminalEvent",
			Event,
			"",
			&Method,
			"terminal.unregisterEvent",
			"TerminalNamespace",
			"subscribed to terminal event",
			"unsubscribed from terminal event",
		)
	}

	/// Subscribe to terminal opens.
	pub fn OnDidOpenTerminal(&self) -> Disposable {
		self.Subscribe("onDidOpenTerminal")
	}

	/// Subscribe to terminal closes.
	pub fn OnDidCloseTerminal(&self) -> Disposable {
		self.Subscribe("onDidCloseTerminal")
	}

	/// Subscribe to active-terminal changes.
	pub fn OnDidChangeActiveTerminal(&self) -> Disposable {
		self.Subscribe("onDidChangeActiveTerminal")
	}

	/// Subscribe to terminal state changes.
	pub fn OnDidChangeTerminalState(&self) -> Disposable {
		self.Subscribe("onDidChangeTerminalState")
	}

	/// Subscribe to terminal shell-integration changes.
	pub fn OnDidChangeTerminalShellIntegration(&self) -> Disposable {
		self.Subscribe("onDidChangeTerminalShellIntegration")
	}
}

impl Default for TerminalNamespace {
	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn CreateTerminalStoresAndDisposes() {
		let Namespace = TerminalNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		let Handle = Namespace.CreateTerminal("water", "/bin/zsh");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Handle.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}
}
