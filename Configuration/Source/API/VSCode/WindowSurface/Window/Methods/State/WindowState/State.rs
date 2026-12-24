//! # VSCode::WindowSurface::Window::Methods::State::WindowState::State: Current window state
//!
//! ## Contract
//!
//! - Current window state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Current window state.
	pub fn State(&self) -> serde_json::Value {
		self.window_state.read().map(|Cache| Cache.clone()).unwrap_or_else(
			|_| {
				serde_json::json!({
					"active": true,
					"focused": true,
					"isFullScreen": false,
					"isMaximized": false,
				})
			},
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
