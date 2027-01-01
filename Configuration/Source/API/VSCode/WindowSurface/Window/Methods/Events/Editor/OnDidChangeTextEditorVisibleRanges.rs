//! # VSCode::WindowSurface::Window::Methods::Events::Editor::OnDidChangeTextEditorVisibleRanges: Subscribe to text-editor visible-range changes
//!
//! ## Contract
//!
//! - Subscribe to text-editor visible-range changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Subscribe to text-editor visible-range changes.
	pub fn OnDidChangeTextEditorVisibleRanges(&self) -> Disposable {
		self.Subscribe("onDidChangeTextEditorVisibleRanges")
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
