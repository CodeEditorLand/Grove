//! # API::VSCode::WindowSurface::WebviewNamespace::Methods::Registration::CreateWebviewPanel: create a webview panel with `ID` and `Title`; returns a `Disposable` that removes the registration and forwards the disposal
//!
//! ## Contract
//!
//! - create a webview panel with `ID` and `Title`; returns a `Disposable`
//!   that removes the registration and forwards the disposal.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWebviewNamespace {
	/// Create a webview panel with `ID` and `Title`; returns a `Disposable`
	/// that removes the registration and forwards the disposal.
	pub fn CreateWebviewPanel(&self, ID: &str, Title: &str) -> Disposable {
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

				let _ = Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						let _ = TransportClone.SendNoResponse(&Bytes).await;
					},
				);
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

					let _ = Hosted::Execution::Spawn::Owned(
						Hosted::Execution::Lane::ExecutionLane::Background,
						async move {
							let _ = TransportClone.SendNoResponse(&Bytes).await;
						},
					);
				}
			}
		}))
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
		WindowSurface::WebviewNamespace::WindowSurfaceWebviewNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
