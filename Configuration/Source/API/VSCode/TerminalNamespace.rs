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
//! - Does not track terminal state; it only forwards create/dispose.

use std::sync::Arc;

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
}

impl Clone for TerminalNamespace {
	fn clone(&self) -> Self {
		Self { store:Arc::clone(&self.store), transport:self.transport.clone() }
	}
}

impl TerminalNamespace {
	/// Create a new TerminalNamespace instance (local storage only).
	pub fn new() -> Self {
		Self { store:Arc::new(ProviderStore::default()), transport:None }
	}

	/// Create a new TerminalNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),
		}
	}

	/// Returns the number of active terminal registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }

	/// Create a terminal with `Name` and `Shell`; returns a `Disposable` that
	/// removes the registration and forwards disposal.
	pub fn CreateTerminal(&self, Name:&str, Shell:&str) -> Disposable {
		let Handle = self.store.insert_with_trigger("terminal", Name, Shell);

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

		let TransportForDispose = self.transport.as_ref().map(Arc::clone);

		Disposable::WithCallback(Box::new(move || {
			Store.remove(Handle);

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

		let Disposable = Namespace.CreateTerminal("water", "/bin/zsh");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Disposable.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}
}
