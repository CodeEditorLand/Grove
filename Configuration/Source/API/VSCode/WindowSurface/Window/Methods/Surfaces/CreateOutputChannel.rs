//! # VSCode::WindowSurface::Window::Methods::Surfaces::CreateOutputChannel: Create and show a new output channel
//!
//! ## Contract
//!
//! - Create and show a new output channel
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Create and show a new output channel
	pub fn CreateOutputChannel(&self, name:String) -> OutputChannel {
		match &self.transport {
			Some(t) => OutputChannel::NewWithTransport(name, Arc::clone(t)),

			None => OutputChannel::new(name),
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
