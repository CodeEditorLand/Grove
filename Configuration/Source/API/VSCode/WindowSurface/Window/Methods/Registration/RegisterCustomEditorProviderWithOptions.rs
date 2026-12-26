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

impl Struct {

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
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
			Registration,
		},
		WindowSurface::{
			OutputChannel::Struct as OutputChannel,
			TerminalNamespace::Struct as TerminalNamespace,
			WebviewNamespace::Struct as WebviewNamespace,
			Window::Struct,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
};
