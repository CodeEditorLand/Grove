//! # VSCode::WindowSurface::Window::Methods::State::Cache::VisibleTextEditors: Read the cached visible editors
//!
//! ## Contract
//!
//! - Read the cached visible editors.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Read the cached visible editors.
	pub fn VisibleTextEditors(&self) -> Vec<serde_json::Value> {
		self.visible_editors
			.read()
			.map(|Cache| Cache.clone())
			.unwrap_or_default()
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
