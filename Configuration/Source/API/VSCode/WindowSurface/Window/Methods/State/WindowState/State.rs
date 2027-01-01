//! # VSCode::WindowSurface::Window::Methods::State::WindowState::State: Current window state
//!
//! ## Contract
//!
//! - Current window state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Current window state.
	pub fn State(&self) -> serde_json::Value {
		self.window_state.read().map(|Cache| Cache.clone()).unwrap_or_else(
			|_| {
				serde_json::json!({
					"active": true,
					"focused": true,
					"isFullScreen": false,
					"isMaximized": false,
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
