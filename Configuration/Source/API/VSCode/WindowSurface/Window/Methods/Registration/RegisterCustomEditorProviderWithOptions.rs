//! # VSCode::WindowSurface::Window::Methods::Registration::RegisterCustomEditorProviderWithOptions: Register a custom editor provider for `view_type` and serialize its options (`webviewOptions`, `supportsMultipleEditorsPerDocument`) as the registration label
//!
//! ## Contract
//!
//! - Register a custom editor provider for `view_type` and serialize its
//!   options (`webviewOptions`, `supportsMultipleEditorsPerDocument`) as the
//!   registration label.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Register a custom editor provider for `view_type` and serialize its
	/// options (`webviewOptions`, `supportsMultipleEditorsPerDocument`) as the
	/// registration label.
	pub fn RegisterCustomEditorProviderWithOptions(
		&self,

		view_type:&str,

		options:serde_json::Value,
	) -> Disposable {
		let Label =
			if options.is_null() { String::new() } else { options.to_string() };

		Registration::Register::Fn(
			&self.store,

			&self.transport,

			"customEditorProvider",

			view_type,

			&Label,

			"window.registerCustomEditorProvider",

			"window.unregisterCustomEditorProvider",

			"Window",

			"registered custom editor provider",

			"unregistered custom editor provider",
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
