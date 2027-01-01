//! # VSCode::WindowSurface::Window::Methods::Registration::RegisterFileDecorationProvider: Register a file decoration provider
//!
//! ## Contract
//!
//! - Register a file decoration provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Register a file decoration provider.
	pub fn RegisterFileDecorationProvider(&self, id:&str) -> Disposable {
		Registration::Register::Fn(
			&self.store,

			&self.transport,

			"fileDecorationProvider",

			id,

			"",

			"window.registerFileDecorationProvider",

			"window.unregisterFileDecorationProvider",

			"Window",

			"registered file decoration provider",

			"unregistered file decoration provider",
		)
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
