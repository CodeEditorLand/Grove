//! # VSCode::WindowSurface::Window::Methods::Registration::RegisterCustomEditorProvider: Register a custom editor provider for `view_type`
//!
//! ## Contract
//!
//! - Register a custom editor provider for `view_type`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Register a custom editor provider for `view_type`.
	pub fn RegisterCustomEditorProvider(&self, view_type:&str) -> Disposable {
		self.RegisterCustomEditorProviderWithOptions(
			view_type,
			serde_json::Value::Null,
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
