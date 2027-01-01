//! # VSCode::WindowSurface::Window::Methods::Registration::RegisterWebviewPanelSerializer: Register a webview panel serializer for `view_type`
//!
//! ## Contract
//!
//! - Register a webview panel serializer for `view_type`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {
	/// Register a webview panel serializer for `view_type`.
	pub fn RegisterWebviewPanelSerializer(
		&self,

		view_type: &str,
	) -> Disposable {
		Registration::Register::Fn(
			&self.store,
			&self.transport,
			"webviewSerializer",
			view_type,
			"",
			"window.registerWebviewPanelSerializer",
			"window.unregisterWebviewPanelSerializer",
			"Window",
			"registered webview panel serializer",
			"unregistered webview panel serializer",
		)
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
			Registration,
		},
		WindowSurface::{
			OutputChannel::WindowSurfaceOutputChannel as OutputChannel,
			TerminalNamespace::WindowSurfaceTerminalNamespace as TerminalNamespace,
			WebviewNamespace::WindowSurfaceWebviewNamespace as WebviewNamespace,
			Window::WindowSurfaceWindow,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
