//! # VSCode::WindowSurface::Window::Methods::Events::Editor::OnDidChangeTextEditorSelection: Subscribe to text-editor selection changes
//!
//! ## Contract
//!
//! - Subscribe to text-editor selection changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Subscribe to text-editor selection changes.
	pub fn OnDidChangeTextEditorSelection(&self) -> Disposable {
		self.Subscribe("onDidChangeTextEditorSelection")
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
