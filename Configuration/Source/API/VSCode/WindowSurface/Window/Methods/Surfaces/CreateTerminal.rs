//! # VSCode::WindowSurface::Window::Methods::Surfaces::CreateTerminal: Create a terminal through the terminal namespace
//!
//! ## Contract
//!
//! - Create a terminal through the terminal namespace.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Create a terminal through the terminal namespace.
	pub fn CreateTerminal(&self, name:&str, shell:&str) -> Disposable {
		match &self.transport {
			Some(t) => {
				TerminalNamespace::NewWithTransport(Arc::clone(t))
					.CreateTerminal(name, shell)
			},

			None => TerminalNamespace::new().CreateTerminal(name, shell),
		}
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
