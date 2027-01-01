//! # VSCode::WindowSurface::Window::Methods::Events::General::OnDidChangeActiveColorTheme: Subscribe to active color-theme changes
//!
//! ## Contract
//!
//! - Subscribe to active color-theme changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Subscribe to active color-theme changes.
	pub fn OnDidChangeActiveColorTheme(&self) -> Disposable {
		self.Subscribe("onDidChangeActiveColorTheme")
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
