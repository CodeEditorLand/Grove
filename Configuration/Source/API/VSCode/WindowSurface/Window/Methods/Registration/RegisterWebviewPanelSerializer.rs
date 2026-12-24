//! # VSCode::WindowSurface::Window::Methods::Registration::RegisterWebviewPanelSerializer: Register a webview panel serializer for `view_type`
//!
//! ## Contract
//!
//! - Register a webview panel serializer for `view_type`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::WindowSurface::Window::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::Transport::Strategy::Transport::Enum as Transport;
use crate::API::VSCode::{
	Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore, Registration},
	WindowSurface::{
		OutputChannel::Struct as OutputChannel,
		TerminalNamespace::Struct as TerminalNamespace,
		WebviewNamespace::Struct as WebviewNamespace,
	},
};

impl Struct {
	/// Register a webview panel serializer for `view_type`.
	pub fn RegisterWebviewPanelSerializer(&self, view_type:&str) -> Disposable {
		Registration::Register::Fn(
			&self.store,
			&self.transport,
			"webviewSerializer",
			view_type,
			"",
			"window.registerWebviewPanelSerializer",
			"window.unregisterWebviewPanelSerializer",
			"Window",
			"registered webview panel serializer",
			"unregistered webview panel serializer",
		)
	}
}
