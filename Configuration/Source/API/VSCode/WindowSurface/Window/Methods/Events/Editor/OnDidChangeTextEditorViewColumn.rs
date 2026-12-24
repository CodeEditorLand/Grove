//! # VSCode::WindowSurface::Window::Methods::Events::Editor::OnDidChangeTextEditorViewColumn: Subscribe to text-editor view-column changes
//!
//! ## Contract
//!
//! - Subscribe to text-editor view-column changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Subscribe to text-editor view-column changes.
	pub fn OnDidChangeTextEditorViewColumn(&self) -> Disposable {
		self.Subscribe("onDidChangeTextEditorViewColumn")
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
