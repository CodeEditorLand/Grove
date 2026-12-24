//! # VSCode::WindowSurface::Window::Methods::Events::Notebook::OnDidChangeNotebookEditorSelection: Subscribe to notebook-editor selection changes
//!
//! ## Contract
//!
//! - Subscribe to notebook-editor selection changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Subscribe to notebook-editor selection changes.
	pub fn OnDidChangeNotebookEditorSelection(&self) -> Disposable {
		self.Subscribe("onDidChangeNotebookEditorSelection")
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
