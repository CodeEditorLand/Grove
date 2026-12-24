//! # VSCode::WindowSurface::Window::Methods::State::WindowState::ActiveColorTheme: Current active color theme
//!
//! ## Contract
//!
//! - Current active color theme.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Current active color theme.
	pub fn ActiveColorTheme(&self) -> serde_json::Value {
		self.color_theme.read().map(|Cache| Cache.clone()).unwrap_or_else(
			|_| {
				serde_json::json!({
					"id": "Default Dark Modern",
					"kind": 2,
					"kindName": "dark",
					"label": "Default Dark Modern",
					"semanticHighlighting": false,
					"type": 2,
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
