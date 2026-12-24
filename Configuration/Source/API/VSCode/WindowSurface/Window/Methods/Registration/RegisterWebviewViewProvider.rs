//! # VSCode::WindowSurface::Window::Methods::Registration::RegisterWebviewViewProvider: Register a webview view provider for `view_id`
//!
//! ## Contract
//!
//! - Register a webview view provider for `view_id`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Register a webview view provider for `view_id`.
	pub fn RegisterWebviewViewProvider(&self, view_id:&str) -> Disposable {
		Registration::Register::Fn(
			&self.store,
			&self.transport,
			"webviewView",
			view_id,
			"",
			"window.registerWebviewViewProvider",
			"window.unregisterWebviewViewProvider",
			"Window",
			"registered webview view provider",
			"unregistered webview view provider",
		)
	}
}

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
