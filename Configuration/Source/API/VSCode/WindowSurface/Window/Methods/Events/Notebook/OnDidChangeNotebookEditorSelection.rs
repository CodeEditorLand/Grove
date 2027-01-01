//! # VSCode::WindowSurface::Window::Methods::Events::Notebook::OnDidChangeNotebookEditorSelection: Subscribe to notebook-editor selection changes
//!
//! ## Contract
//!
//! - Subscribe to notebook-editor selection changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Subscribe to notebook-editor selection changes.
	pub fn OnDidChangeNotebookEditorSelection(&self) -> Disposable {
		self.Subscribe("onDidChangeNotebookEditorSelection")
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
			Registration,
		},
		WindowSurface::{
			OutputChannel::WindowSurfaceOutputChannel as OutputChannel,
			TerminalNamespace::WindowSurfaceTerminalNamespace as TerminalNamespace,
			WebviewNamespace::WindowSurfaceWebviewNamespace as WebviewNamespace,
			Window::WindowSurfaceWindow,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
