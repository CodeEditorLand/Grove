//! # API::VSCode::WindowSurface::WebviewNamespace::Methods::Registration::RegisterWebviewViewProvider: Register a webview view provider for `ViewID`
//!
//! ## Contract
//!
//! - Register a webview view provider for `ViewID`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWebviewNamespace {

	/// Register a webview view provider for `ViewID`.
	pub fn RegisterWebviewViewProvider(&self, ViewID:&str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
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
