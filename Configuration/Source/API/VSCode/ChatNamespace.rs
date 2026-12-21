//! # VSCode::ChatNamespace: the `chat` API surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build the
//!   namespace with an empty registration store and an optional transport.
//! - `RegisterChatParticipant(<Id>, <Label>) -> Disposable`: stores a
//!   registration under `"chat"` with `<Id>` as selector and `<Label>` as
//!   trigger text, forwards a `chat.registerChatParticipant` notification
//!   (`{extension_id, handle, id, label}`) when a transport is wired, and
//!   returns a `Disposable` that removes it and forwards
//!   `chat.unregisterChatParticipant` (`{extension_id, handle}`).
//! - `ActiveRegistrationCount() -> usize`: number of stored registrations.
//! - `MUST NOT` block the caller on the transport: notification sends are
//!   spawned and never awaited (mechanism: `tokio::spawn`).
//!
//! ## Limits
//!
//! - Does not send the participant object to Mountain, only the id and label
//!   strings; chat requests, context and responses are not forwarded.
//! - Serialization failures for forwarded notifications are discarded.
//! - Does not track chat state; it only forwards register/unregister.

use std::sync::Arc;

use serde_json;

use super::{Disposable::Disposable, ProviderStore::ProviderStore};
use crate::{Transport::Strategy::Transport, dev_log};

/// Chat namespace - the `vscode.chat` surface.
#[derive(Debug)]
pub struct ChatNamespace {
	/// Active chat-participant registrations.
	store:Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding requests.
	transport:Option<Arc<Transport>>,
}

impl Clone for ChatNamespace {
	fn clone(&self) -> Self {
		Self { store:Arc::clone(&self.store), transport:self.transport.clone() }
	}
}

impl ChatNamespace {
	/// Create a new ChatNamespace instance (local storage only).
	pub fn new() -> Self {
		Self { store:Arc::new(ProviderStore::default()), transport:None }
	}

	/// Create a new ChatNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),
		}
	}

	/// Returns the number of active chat-participant registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }

	/// Register a chat participant with `Id` and `Label`; returns a
	/// `Disposable` that removes the registration and forwards disposal.
	pub fn RegisterChatParticipant(&self, Id:&str, Label:&str) -> Disposable {
		let Handle = self.store.insert_with_trigger("chat", Id, Label);

		dev_log!(
			"extensions",
			"[ChatNamespace] registered chat participant handle={} id={}",
			Handle,
			Id
		);

		if let Some(Transport) = &self.transport {
			let Notification = serde_json::json!({
				"method": "chat.registerChatParticipant",
				"parameters": {
					"extension_id": "grove-extension",
					"handle": Handle,
					"id": Id,
					"label": Label,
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
				"[ChatNamespace] unregistered chat participant handle={}",
				Handle
			);

			if let Some(Transport) = &TransportForDispose {
				let Notification = serde_json::json!({
					"method": "chat.unregisterChatParticipant",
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

impl Default for ChatNamespace {
	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn RegisterChatParticipantStoresAndDisposes() {
		let Namespace = ChatNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		let Disposable = Namespace.RegisterChatParticipant("water", "Water");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Disposable.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}
}
