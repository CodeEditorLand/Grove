//! # VSCode::WindowSurface::Window::Methods::Events::Notebook::OnDidChangeActiveNotebookEditor: Subscribe to active notebook-editor changes
//!
//! ## Contract
//!
//! - Subscribe to active notebook-editor changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Subscribe to active notebook-editor changes.
	pub fn OnDidChangeActiveNotebookEditor(&self) -> Disposable {
		self.Subscribe("onDidChangeActiveNotebookEditor")
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
			Registration,
		},
		WindowSurface::{
			OutputChannel::Struct as OutputChannel,
			TerminalNamespace::Struct as TerminalNamespace,
			WebviewNamespace::Struct as WebviewNamespace,
			Window::Struct,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
};
