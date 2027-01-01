//! # VSCode::WindowSurface::Window::Methods::Registration::RegisterURIHandler: Register a URI handler
//!
//! ## Contract
//!
//! - Register a URI handler.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Register a URI handler.
	pub fn RegisterURIHandler(&self, handle:&str) -> Disposable {
		Registration::Register::Fn(
			&self.store,

			&self.transport,

			"uriHandler",

			handle,

			"",

			"window.registerUriHandler",

			"window.unregisterUriHandler",

			"Window",

			"registered uri handler",

			"unregistered uri handler",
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
