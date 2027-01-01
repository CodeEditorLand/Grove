//! # VSCode::WindowSurface::Window::Methods::Events::General::OnDidChangeWindowState: Subscribe to window state changes
//!
//! ## Contract
//!
//! - Subscribe to window state changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Subscribe to window state changes.
	pub fn OnDidChangeWindowState(&self) -> Disposable {
		self.Subscribe("onDidChangeWindowState")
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
