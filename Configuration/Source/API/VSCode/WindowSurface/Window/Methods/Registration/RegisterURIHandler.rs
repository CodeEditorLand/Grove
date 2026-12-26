//! # VSCode::WindowSurface::Window::Methods::Registration::RegisterURIHandler: Register a URI handler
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
	pub fn RegisterURIHandler(&self, handle:&str) -> Disposable {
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
