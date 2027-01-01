//! # VSCode::WindowSurface::Window::Methods::Events::Editor::OnDidChangeActiveTextEditor: Subscribe to active text-editor changes
//!
//! ## Contract
//!
//! - Subscribe to active text-editor changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Subscribe to active text-editor changes.
	pub fn OnDidChangeActiveTextEditor(&self) -> Disposable {
		self.Subscribe("onDidChangeActiveTextEditor")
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
