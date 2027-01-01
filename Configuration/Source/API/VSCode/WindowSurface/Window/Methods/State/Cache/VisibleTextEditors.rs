//! # VSCode::WindowSurface::Window::Methods::State::Cache::VisibleTextEditors: Read the cached visible editors
//!
//! ## Contract
//!
//! - Read the cached visible editors.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Read the cached visible editors.
	pub fn VisibleTextEditors(&self) -> Vec<serde_json::Value> {
		self.visible_editors
			.read()
			.map(|Cache| Cache.clone())
			.unwrap_or_default()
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
