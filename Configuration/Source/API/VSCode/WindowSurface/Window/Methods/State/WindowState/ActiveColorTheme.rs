//! # VSCode::WindowSurface::Window::Methods::State::WindowState::ActiveColorTheme: Current active color theme
//!
//! ## Contract
//!
//! - Current active color theme.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Current active color theme.
	pub fn ActiveColorTheme(&self) -> serde_json::Value {
		self.color_theme.read().map(|Cache| Cache.clone()).unwrap_or_else(
			|_| {
				serde_json::json!({
					"id": "Default Dark Modern",
					"kind": 2,
					"kindName": "dark",
					"label": "Default Dark Modern",
					"semanticHighlighting": false,
					"type": 2,
				})
			},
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
