//! # VSCode::WindowSurface::Window::Methods::Surfaces::CreateWebviewPanel: Create a webview panel through the webview namespace
//!
//! ## Contract
//!
//! - Create a webview panel through the webview namespace.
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
	/// Create a webview panel through the webview namespace.
	pub fn CreateWebviewPanel(&self, id:&str, title:&str) -> Disposable {
		match &self.transport {
			Some(t) => {
				WebviewNamespace::NewWithTransport(Arc::clone(t))
					.CreateWebviewPanel(id, title)
			},

			None => WebviewNamespace::new().CreateWebviewPanel(id, title),
		}
	}
}
