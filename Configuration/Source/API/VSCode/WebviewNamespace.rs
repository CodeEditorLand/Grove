//! # VSCode::WebviewNamespace: the `webview` API surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build the
//!   namespace with an empty registration store and an optional transport.
//! - `CreateWebviewPanel(<ID>, <Title>) -> Disposable`: stores a registration
//!   under `"webview"` with `<ID>` as selector and `<Title>` as trigger text,
//!   forwards a `webview.createWebviewPanel` notification (`{extension_id,
//!   handle, id, title}`) when a transport is wired, and returns a `Disposable`
//!   that removes it and forwards `webview.disposeWebviewPanel`
//!   (`{extension_id, handle}`).
//! - `ActiveRegistrationCount() -> usize`: number of stored registrations.
//! - `RegisterWebviewViewProvider(<ViewID>) -> Disposable` and
//!   `RegisterWebviewPanelSerializer(<ViewType>) -> Disposable`: register and
//!   forward their lifecycle notifications.
//! - `MUST NOT` block the caller on the transport: notification sends are
//!   spawned and never awaited (mechanism: `tokio::spawn`).
//!
//! ## Limits
//!
//! - Does not send the webview options or HTML to Mountain, only the id and
//!   title strings; message passing, `postMessage` and `onDidReceiveMessage`
//!   are not forwarded.
//! - Serialization failures for forwarded notifications are discarded.
//! - Does not track webview state; it only forwards create/dispose.

use std::sync::Arc;

use serde_json;

use super::{Disposable::Disposable, ProviderStore::ProviderStore};
use crate::{Transport::Strategy::Transport, dev_log};

/// Webview namespace - the `vscode.window.createWebviewPanel` surface.
#[derive(Debug)]
pub struct WebviewNamespace {
	/// Active webview-panel registrations.
	store:Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding requests.
	transport:Option<Arc<Transport>>,
}

impl Clone for WebviewNamespace {
	fn clone(&self) -> Self {
		Self { store:Arc::clone(&self.store), transport:self.transport.clone() }
	}
}

impl WebviewNamespace {
	/// Create a new WebviewNamespace instance (local storage only).
	pub fn new() -> Self {
		Self { store:Arc::new(ProviderStore::default()), transport:None }
	}

	/// Create a new WebviewNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),
		}
	}

	/// Returns the number of active webview-panel registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }

	/// Create a webview panel with `ID` and `Title`; returns a `Disposable`
	/// that removes the registration and forwards the disposal.
	pub fn CreateWebviewPanel(&self, ID:&str, Title:&str) -> Disposable {
		let Handle = self.store.insert_with_trigger("webview", ID, Title);

		dev_log!(
			"extensions",
			"[WebviewNamespace] created webview panel handle={} id={}",
			Handle,
			ID
		);

		if let Some(Transport) = &self.transport {
			let Notification = serde_json::json!({
				"method": "webview.createWebviewPanel",
				"parameters": {
					"extension_id": "grove-extension",
					"handle": Handle,
					"id": ID,
					"title": Title,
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
				"[WebviewNamespace] disposed webview panel handle={}",
				Handle
			);

			if let Some(Transport) = &TransportForDispose {
				let Notification = serde_json::json!({
					"method": "webview.disposeWebviewPanel",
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

	/// Register a webview view provider for `ViewID`.
	pub fn RegisterWebviewViewProvider(&self, ViewID:&str) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"webviewViewProvider",
			ViewID,
			"",
			"webview.registerWebviewViewProvider",
			"webview.unregisterWebviewViewProvider",
			"WebviewNamespace",
			"registered webview view provider",
			"unregistered webview view provider",
		)
	}

	/// Register a webview panel serializer for `ViewType`.
	pub fn RegisterWebviewPanelSerializer(&self, ViewType:&str) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"webviewPanelSerializer",
			ViewType,
			"",
			"webview.registerWebviewPanelSerializer",
			"webview.unregisterWebviewPanelSerializer",
			"WebviewNamespace",
			"registered webview panel serializer",
			"unregistered webview panel serializer",
		)
	}
}

impl Default for WebviewNamespace {
	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn CreateWebviewPanelStoresAndDisposes() {
		let Namespace = WebviewNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		let Handle = Namespace.CreateWebviewPanel("water", "Water");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Handle.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}
}
