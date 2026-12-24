//! # VSCode::WindowSurface::Window::Methods::State::WindowState::PrimeActiveColorTheme: Prime the cached active color theme
//!
//! ## Contract
//!
//! - Prime the cached active color theme.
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
	/// Prime the cached active color theme.
	pub fn PrimeActiveColorTheme(&self, theme:serde_json::Value) {
		if let Ok(mut Cache) = self.color_theme.write() {
			*Cache = theme;
		}
	}
}
