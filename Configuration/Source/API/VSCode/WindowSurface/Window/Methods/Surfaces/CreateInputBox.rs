//! # VSCode::WindowSurface::Window::Methods::Surfaces::CreateInputBox: Register an input-box surface
//!
//! ## Contract
//!
//! - Register an input-box surface.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Register an input-box surface.
	pub fn CreateInputBox(&self) -> Disposable {
		Registration::Register::Fn(
			&self.store,

			&self.transport,

			"inputBox",

			"inputBox",

			"",

			"window.createInputBox",

			"window.disposeInputBox",

			"Window",

			"created input box",

			"disposed input box",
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
