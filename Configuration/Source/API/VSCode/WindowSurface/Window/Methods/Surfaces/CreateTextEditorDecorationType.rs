//! # VSCode::WindowSurface::Window::Methods::Surfaces::CreateTextEditorDecorationType: Register a text-editor decoration type
//!
//! ## Contract
//!
//! - Register a text-editor decoration type.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Register a text-editor decoration type.
	pub fn CreateTextEditorDecorationType(&self, id:&str) -> Disposable {
		Registration::Register::Fn(
			&self.store,

			&self.transport,

			"textEditorDecorationType",

			id,

			"",

			"window.createTextEditorDecorationType",

			"window.disposeTextEditorDecorationType",

			"Window",

			"created text editor decoration type",

			"disposed text editor decoration type",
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
