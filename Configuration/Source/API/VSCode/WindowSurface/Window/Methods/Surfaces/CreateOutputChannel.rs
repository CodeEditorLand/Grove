//! # VSCode::WindowSurface::Window::Methods::Surfaces::CreateOutputChannel: Create and show a new output channel
//!
//! ## Contract
//!
//! - Create and show a new output channel
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Create and show a new output channel
	pub fn CreateOutputChannel(&self, name:String) -> OutputChannel {
		match &self.transport {
			Some(t) => OutputChannel::NewWithTransport(name, Arc::clone(t)),

			None => OutputChannel::new(name),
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
