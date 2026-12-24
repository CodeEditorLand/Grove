//! # VSCode::WindowSurface::Window::Methods::State::Cache::PrimeVisibleTextEditors: Prime the cached visible editors
//!
//! ## Contract
//!
//! - Prime the cached visible editors.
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
	/// Prime the cached visible editors.
	pub fn PrimeVisibleTextEditors(&self, editors:Vec<serde_json::Value>) {
		if let Ok(mut Cache) = self.visible_editors.write() {
			*Cache = editors;
		}
	}
}
