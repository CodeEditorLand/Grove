//! # VSCode::WindowSurface::Window::Methods::Surfaces::CreateQuickPick: Register a quick-pick input surface
//!
//! ## Contract
//!
//! - Register a quick-pick input surface.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Register a quick-pick input surface.
	pub fn CreateQuickPick(&self) -> Disposable {
		Registration::Register::Fn(
			&self.store,

			&self.transport,

			"quickPick",

			"quickPick",

			"",

			"window.createQuickPick",

			"window.disposeQuickPick",

			"Window",

			"created quick pick",

			"disposed quick pick",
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
