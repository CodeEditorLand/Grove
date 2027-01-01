//! # VSCode::WindowSurface::Window::Methods::State::Cache::PrimeVisibleTextEditors: Prime the cached visible editors
//!
//! ## Contract
//!
//! - Prime the cached visible editors.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Prime the cached visible editors.
	pub fn PrimeVisibleTextEditors(&self, editors:Vec<serde_json::Value>) {
		if let Ok(mut Cache) = self.visible_editors.write() {
			*Cache = editors;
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
