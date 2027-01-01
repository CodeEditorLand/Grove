//! # VSCode::WindowSurface::Window::Methods::Surfaces::CreateWebviewPanel: Create a webview panel through the webview namespace
//!
//! ## Contract
//!
//! - Create a webview panel through the webview namespace.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {
	/// Create a webview panel through the webview namespace.
	pub fn CreateWebviewPanel(&self, id: &str, title: &str) -> Disposable {
		match &self.transport {
			Some(t) => {
				WebviewNamespace::NewWithTransport(Arc::clone(t))
					.CreateWebviewPanel(id, title)
			},

			None => WebviewNamespace::new().CreateWebviewPanel(id, title),
		}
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
