//! # VSCode::NotebooksNamespace: the `notebooks` API surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build the
//!   namespace with an empty registration store and an optional transport.
//! - `RegisterNotebookSerializer(<Id>, <Label>) -> Disposable`: stores a
//!   registration under `"notebooks"` with `<Id>` as selector and `<Label>` as
//!   trigger text, forwards a `notebooks.registerNotebookSerializer`
//!   notification (`{extension_id, handle, id, label}`) when a transport is
//!   wired, and returns a `Disposable` that removes it and forwards
//!   `notebooks.disposeNotebookSerializer` (`{extension_id, handle}`).
//! - `ActiveRegistrationCount() -> usize`: number of stored registrations.
//! - `MUST NOT` block the caller on the transport: notification sends are
//!   spawned and never awaited (mechanism: `tokio::spawn`).
//!
//! ## Limits
//!
//! - Does not send the serializer object to Mountain, only the id and label
//!   strings; notebook document content, cells and renderers are not forwarded.
//! - Serialization failures for forwarded notifications are discarded.
//! - Does not track notebook state; it only forwards register/dispose.

use std::sync::Arc;

use serde_json;

use super::{Disposable::Disposable, ProviderStore::ProviderStore};

use crate::{Transport::Strategy::Transport, dev_log};

/// Notebooks namespace - the `vscode.notebooks` surface.
#[derive(Debug)]
pub struct NotebooksNamespace {

	/// Active notebook-serializer registrations.
	store:Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding requests.
	transport:Option<Arc<Transport>>,
}

impl Clone for NotebooksNamespace {

	fn clone(&self) -> Self {
		Self { store:Arc::clone(&self.store), transport:self.transport.clone() }
	}
}

impl NotebooksNamespace {

	/// Create a new NotebooksNamespace instance (local storage only).
	pub fn new() -> Self {
		Self { store:Arc::new(ProviderStore::default()), transport:None }
	}

	/// Create a new NotebooksNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),
		}
	}

	/// Returns the number of active notebook-serializer registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }

	/// Register a notebook serializer with `Id` and `Label`; returns a
	/// `Disposable` that removes the registration and forwards the disposal.
	pub fn RegisterNotebookSerializer(
		&self,

		Id:&str,

		Label:&str,
	) -> Disposable {
		let Handle = self.store.insert_with_trigger("notebooks", Id, Label);

		dev_log!(
			"extensions",

			"[NotebooksNamespace] registered notebook serializer handle={} id={}",

			Handle,

			Id
		);

		if let Some(Transport) = &self.transport {
			let Notification = serde_json::json!({
				"method": "notebooks.registerNotebookSerializer",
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

				"[NotebooksNamespace] disposed notebook serializer handle={}",

				Handle
			);

			if let Some(Transport) = &TransportForDispose {
				let Notification = serde_json::json!({
					"method": "notebooks.disposeNotebookSerializer",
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

impl Default for NotebooksNamespace {

	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn RegisterNotebookSerializerStoresAndDisposes() {
		let Namespace = NotebooksNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		let Disposable = Namespace.RegisterNotebookSerializer("water", "Water");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Disposable.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}
}
