//! # VSCode::WindowSurface::Window::Methods::Registration::RegisterUriHandler: Register a URI handler
//!
//! ## Contract
//!
//! - Register a URI handler.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Register a URI handler.
	pub fn RegisterUriHandler(&self, handle:&str) -> Disposable {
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
