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
		let Handle = self.store.insert_with_trigger("comments", Id, Label);

		dev_log!(
			"extensions",

			"[CommentsNamespace] created comment controller handle={} id={}",

			Handle,

			Id
		);

		if let Some(Transport) = &self.transport {
			let Notification = serde_json::json!({
				"method": "comments.createCommentController",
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

				"[CommentsNamespace] disposed comment controller handle={}",

				Handle
			);

			if let Some(Transport) = &TransportForDispose {
				let Notification = serde_json::json!({
					"method": "comments.disposeCommentController",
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
