//! # VSCode::WindowSurface::Window::Methods::State::WindowState::PrimeWindowState: Prime the cached window state
//!
//! ## Contract
//!
//! - Prime the cached window state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {
	/// Prime the cached window state.
	pub fn PrimeWindowState(&self, state: serde_json::Value) {
		if let Ok(mut Cache) = self.window_state.write() {
			*Cache = state;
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
