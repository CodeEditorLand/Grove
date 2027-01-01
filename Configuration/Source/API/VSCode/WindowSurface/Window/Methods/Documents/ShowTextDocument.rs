//! # VSCode::WindowSurface::Window::Methods::Documents::ShowTextDocument: Open the text document at `uri` and return the editor description
//!
//! ## Contract
//!
//! - Open the text document at `uri` and return the editor description.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {
	/// Open the text document at `uri` and return the editor description.
	pub async fn ShowTextDocument(
		&self,

		uri: String,
	) -> Result<Option<serde_json::Value>, String> {
		if self.transport.is_none() {
			return Ok(None);
		}

		self.ShowTextDocumentWithOptions(uri, None).await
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
