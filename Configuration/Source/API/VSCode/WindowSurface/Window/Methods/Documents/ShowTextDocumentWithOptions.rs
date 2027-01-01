//! # VSCode::WindowSurface::Window::Methods::Documents::ShowTextDocumentWithOptions: Open the text document at `uri` with editor options
//!
//! ## Contract
//!
//! - Open the text document at `uri` with editor options.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Open the text document at `uri` with editor options.
	///
	/// Sends `window:showTextDocument` with `{ uri, options }`; when the host
	/// has no handler (or no transport is wired) it builds a local editor
	/// descriptor, primes the active-editor cache and returns it.
	pub async fn ShowTextDocumentWithOptions(
		&self,

		uri:String,

		options:Option<serde_json::Value>,
	) -> Result<Option<serde_json::Value>, String> {
		match self
			.Request(
				"window:showTextDocument",

				serde_json::json!({
					"options": options.clone(),
					"uri": uri.clone(),
				}),
			)
			.await
		{
			Ok(Some(Editor)) => {
				self.PrimeActiveTextEditor(Some(Editor.clone()));

				Ok(Some(Editor))
			},

			Ok(None) | Err(_) => {
				let Editor = serde_json::json!({
					"document": { "uri": uri },
					"options": options,
					"uri": uri,
				});

				self.PrimeActiveTextEditor(Some(Editor.clone()));

				Ok(Some(Editor))
			},
		}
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
