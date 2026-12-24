//! # VSCode::WindowSurface::Window::Methods::State::WindowState::PrimeWindowState: Prime the cached window state
//!
//! ## Contract
//!
//! - Prime the cached window state.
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
	/// Prime the cached window state.
	pub fn PrimeWindowState(&self, state:serde_json::Value) {
		if let Ok(mut Cache) = self.window_state.write() {
			*Cache = state;
		}
	}
}
