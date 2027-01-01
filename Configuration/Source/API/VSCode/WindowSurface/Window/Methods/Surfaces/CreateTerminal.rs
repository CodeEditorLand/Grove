//! # VSCode::WindowSurface::Window::Methods::Surfaces::CreateTerminal: Create a terminal through the terminal namespace
//!
//! ## Contract
//!
//! - Create a terminal through the terminal namespace.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {
	/// Create a terminal through the terminal namespace.
	pub fn CreateTerminal(&self, name: &str, shell: &str) -> Disposable {
		match &self.transport {
			Some(t) => {
				TerminalNamespace::NewWithTransport(Arc::clone(t))
					.CreateTerminal(name, shell)
			},

			None => TerminalNamespace::new().CreateTerminal(name, shell),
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
