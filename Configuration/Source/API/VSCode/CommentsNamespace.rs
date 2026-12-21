//! # VSCode::CommentsNamespace: the `comments` API surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build the
//!   namespace with an empty registration store and an optional transport.
//! - `CreateCommentController(<Id>, <Label>) -> Disposable`: stores a
//!   registration under `"comments"` with `<Id>` as selector and `<Label>` as
//!   trigger text, forwards a `comments.createCommentController` notification
//!   (`{extension_id, handle, id, label}`) when a transport is wired, and
//!   returns a `Disposable` that removes it and forwards
//!   `comments.disposeCommentController` (`{extension_id, handle}`).
//! - `ActiveRegistrationCount() -> usize`: number of stored registrations.
//! - `MUST NOT` block the caller on the transport: notification sends are
//!   spawned and never awaited (mechanism: `tokio::spawn`).
//!
//! ## Limits
//!
//! - Does not send the controller object to Mountain, only the id and label
//!   strings; comment threads, reply commands and reaction handlers are not
//!   forwarded.
//! - Serialization failures for forwarded notifications are discarded.
//! - Does not track comment-thread state; it only forwards create/dispose.

use std::sync::Arc;

use serde_json;

use super::{Disposable::Disposable, ProviderStore::ProviderStore};
use crate::{Transport::Strategy::Transport, dev_log};

/// Comments namespace - the `vscode.comments` surface.
#[derive(Debug)]
pub struct CommentsNamespace {
	/// Active comment-controller registrations.
	store:Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding requests.
	transport:Option<Arc<Transport>>,
}

impl Clone for CommentsNamespace {
	fn clone(&self) -> Self {
		Self { store:Arc::clone(&self.store), transport:self.transport.clone() }
	}
}

impl CommentsNamespace {
	/// Create a new CommentsNamespace instance (local storage only).
	pub fn new() -> Self {
		Self { store:Arc::new(ProviderStore::default()), transport:None }
	}

	/// Create a new CommentsNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),
		}
	}

	/// Returns the number of active comment-controller registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }

	/// Create a comment controller with `Id` and `Label`; returns a
	/// `Disposable` that removes the registration and forwards the disposal.
	pub fn CreateCommentController(&self, Id:&str, Label:&str) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"comments",
			Id,
			Label,
			"comments.createCommentController",
			"comments.disposeCommentController",
			"CommentsNamespace",
			"created comment controller",
			"disposed comment controller",
		)
	}
}

impl Default for CommentsNamespace {
	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn CreateCommentControllerStoresAndDisposes() {
		let Namespace = CommentsNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		let Disposable = Namespace.CreateCommentController("water", "Water");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Disposable.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}
}
