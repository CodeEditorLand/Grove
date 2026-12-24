//! # VSCode::WindowSurface::Window::Methods::State::Cache::PrimeActiveTextEditor: Prime the cached active editor
//!
//! ## Contract
//!
//! - Prime the cached active editor.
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
	/// Prime the cached active editor.
	pub fn PrimeActiveTextEditor(&self, editor:Option<serde_json::Value>) {
		if let Ok(mut Cache) = self.active_editor.write() {
			*Cache = editor;
		}
	}
}
