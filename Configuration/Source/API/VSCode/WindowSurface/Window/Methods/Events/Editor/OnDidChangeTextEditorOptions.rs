//! # VSCode::WindowSurface::Window::Methods::Events::Editor::OnDidChangeTextEditorOptions: Subscribe to text-editor option changes
//!
//! ## Contract
//!
//! - Subscribe to text-editor option changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Subscribe to text-editor option changes.
	pub fn OnDidChangeTextEditorOptions(&self) -> Disposable {
		self.Subscribe("onDidChangeTextEditorOptions")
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
