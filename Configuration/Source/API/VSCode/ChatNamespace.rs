//! # VSCode::ChatNamespace: the `chat` API surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build the
//!   namespace with an empty registration store and an optional transport.
//! - `RegisterChatParticipant(<ID>, <Label>) -> Disposable`: stores a
//!   registration under `"chat"` with `<ID>` as selector and `<Label>` as
//!   trigger text, forwards a `chat.registerChatParticipant` notification
//!   (`{extension_id, handle, id, label}`) when a transport is wired, and
//!   returns a `Disposable` that removes it and forwards
//!   `chat.unregisterChatParticipant` (`{extension_id, handle}`).
//! - `ActiveRegistrationCount() -> usize`: number of stored registrations.
//! - `CreateChatParticipant(<ID>, <Label>) -> Disposable`: alias for
//!   `RegisterChatParticipant` matching the VS Code name.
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

	/// Register a chat participant with `ID` and `Label`; returns a
	/// `Disposable` that removes the registration and forwards disposal.
	pub fn RegisterChatParticipant(&self, ID:&str, Label:&str) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"chat",
			ID,
			Label,
			"chat.registerChatParticipant",
			"chat.unregisterChatParticipant",
			"ChatNamespace",
			"registered chat participant",
			"unregistered chat participant",
		)
	}

	/// Create a chat participant (VS Code spelling).
	pub fn CreateChatParticipant(&self, ID:&str, Label:&str) -> Disposable {
		self.RegisterChatParticipant(ID, Label)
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

		let Handle = Namespace.RegisterChatParticipant("water", "Water");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Handle.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}
}
