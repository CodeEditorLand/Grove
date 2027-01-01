//! # VSCode::WindowSurface::Window::Methods::State::Cache::PrimeActiveTextEditor: Prime the cached active editor
//!
//! ## Contract
//!
//! - Prime the cached active editor.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Prime the cached active editor.
	pub fn PrimeActiveTextEditor(&self, editor:Option<serde_json::Value>) {
		if let Ok(mut Cache) = self.active_editor.write() {
			*Cache = editor;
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
