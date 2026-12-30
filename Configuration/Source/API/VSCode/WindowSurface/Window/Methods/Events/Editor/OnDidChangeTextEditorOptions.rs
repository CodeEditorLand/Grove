//! # VSCode::WindowSurface::Window::Methods::Events::Editor::OnDidChangeTextEditorOptions: Subscribe to text-editor option changes
//!
//! ## Contract
//!
//! - Subscribe to text-editor option changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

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
