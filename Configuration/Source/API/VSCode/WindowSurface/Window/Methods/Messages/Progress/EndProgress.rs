//! # VSCode::WindowSurface::Window::Methods::Messages::Progress::EndProgress: End a progress id (`progress:end`)
//!
//! ## Contract
//!
//! - End a progress id (`progress:end`).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// End a progress id (`progress:end`).
	pub fn EndProgress(&self, id:&str) -> Result<(), String> {
		self.Notify("progress:end", serde_json::json!([id]));

		Ok(())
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
