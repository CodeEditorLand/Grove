//! # VSCode::WindowSurface::Window::Methods::State::WindowState::PrimeActiveColorTheme: Prime the cached active color theme
//!
//! ## Contract
//!
//! - Prime the cached active color theme.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Prime the cached active color theme.
	pub fn PrimeActiveColorTheme(&self, theme:serde_json::Value) {
		if let Ok(mut Cache) = self.color_theme.write() {
			*Cache = theme;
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
