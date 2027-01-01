//! # VSCode::WindowSurface::Window::Methods::Events::Editor::OnDidChangeTextEditorSelection: Subscribe to text-editor selection changes
//!
//! ## Contract
//!
//! - Subscribe to text-editor selection changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Subscribe to text-editor selection changes.
	pub fn OnDidChangeTextEditorSelection(&self) -> Disposable {
		self.Subscribe("onDidChangeTextEditorSelection")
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
