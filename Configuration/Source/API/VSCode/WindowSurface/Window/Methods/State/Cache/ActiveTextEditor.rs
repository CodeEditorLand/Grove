//! # VSCode::WindowSurface::Window::Methods::State::Cache::ActiveTextEditor: Read the cached active editor
//!
//! ## Contract
//!
//! - Read the cached active editor.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Read the cached active editor.
	pub fn ActiveTextEditor(&self) -> Option<serde_json::Value> {
		self.active_editor.read().ok().and_then(|Cache| Cache.clone())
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
