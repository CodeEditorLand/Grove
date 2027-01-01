//! # VSCode::WindowSurface::Window::Methods::Registration::RegisterWebviewViewProvider: Register a webview view provider for `view_id`
//!
//! ## Contract
//!
//! - Register a webview view provider for `view_id`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Register a webview view provider for `view_id`.
	pub fn RegisterWebviewViewProvider(&self, view_id:&str) -> Disposable {
		Registration::Register::Fn(
			&self.store,

			&self.transport,

			"webviewView",

			view_id,

			"",

			"window.registerWebviewViewProvider",

			"window.unregisterWebviewViewProvider",

			"Window",

			"registered webview view provider",

			"unregistered webview view provider",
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
