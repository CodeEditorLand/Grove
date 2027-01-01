//! # API::VSCode::WindowSurface::WebviewNamespace::Methods::Registration::RegisterWebviewPanelSerializer: Register a webview panel serializer for `ViewType`
//!
//! ## Contract
//!
//! - Register a webview panel serializer for `ViewType`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWebviewNamespace {

	/// Register a webview panel serializer for `ViewType`.
	pub fn RegisterWebviewPanelSerializer(&self, ViewType:&str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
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
