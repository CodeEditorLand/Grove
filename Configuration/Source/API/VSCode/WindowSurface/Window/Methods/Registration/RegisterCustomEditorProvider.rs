//! # VSCode::WindowSurface::Window::Methods::Registration::RegisterCustomEditorProvider: Register a custom editor provider for `view_type`
//!
//! ## Contract
//!
//! - Register a custom editor provider for `view_type`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Register a custom editor provider for `view_type`.
	pub fn RegisterCustomEditorProvider(&self, view_type:&str) -> Disposable {
		self.RegisterCustomEditorProviderWithOptions(
			view_type,

			serde_json::Value::Null,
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
