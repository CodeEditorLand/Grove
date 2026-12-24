//! # VSCode::WindowSurface::Window::Methods::Surfaces::CreateTextEditorDecorationType: Register a text-editor decoration type
//!
//! ## Contract
//!
//! - Register a text-editor decoration type.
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
	/// Register a text-editor decoration type.
	pub fn CreateTextEditorDecorationType(&self, id:&str) -> Disposable {
		Registration::Register::Fn(
			&self.store,
			&self.transport,
			"textEditorDecorationType",
			id,
			"",
			"window.createTextEditorDecorationType",
			"window.disposeTextEditorDecorationType",
			"Window",
			"created text editor decoration type",
			"disposed text editor decoration type",
		)
	}
}
