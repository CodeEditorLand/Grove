//! # VSCode::WindowSurface::Window::Methods::Registration::RegisterFileDecorationProvider: Register a file decoration provider
//!
//! ## Contract
//!
//! - Register a file decoration provider.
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
	/// Register a file decoration provider.
	pub fn RegisterFileDecorationProvider(&self, id:&str) -> Disposable {
		Registration::Register::Fn(
			&self.store,
			&self.transport,
			"fileDecorationProvider",
			id,
			"",
			"window.registerFileDecorationProvider",
			"window.unregisterFileDecorationProvider",
			"Window",
			"registered file decoration provider",
			"unregistered file decoration provider",
		)
	}
}
