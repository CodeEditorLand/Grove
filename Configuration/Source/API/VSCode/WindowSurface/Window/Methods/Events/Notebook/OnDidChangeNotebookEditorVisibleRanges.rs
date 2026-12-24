//! # VSCode::WindowSurface::Window::Methods::Events::Notebook::OnDidChangeNotebookEditorVisibleRanges: Subscribe to notebook-editor visible-range changes
//!
//! ## Contract
//!
//! - Subscribe to notebook-editor visible-range changes.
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
	/// Subscribe to notebook-editor visible-range changes.
	pub fn OnDidChangeNotebookEditorVisibleRanges(&self) -> Disposable {
		self.Subscribe("onDidChangeNotebookEditorVisibleRanges")
	}
}
