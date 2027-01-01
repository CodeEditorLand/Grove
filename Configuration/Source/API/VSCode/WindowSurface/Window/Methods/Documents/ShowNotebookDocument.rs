//! # VSCode::WindowSurface::Window::Methods::Documents::ShowNotebookDocument: Open the notebook document at `uri` and return the editor description
//!
//! ## Contract
//!
//! - Open the notebook document at `uri` and return the editor description.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Open the notebook document at `uri` and return the editor description.
	pub async fn ShowNotebookDocument(
		&self,

		uri:String,
	) -> Result<Option<serde_json::Value>, String> {
		match self
			.Request(
				"window:showNotebookDocument",

				serde_json::json!({ "uri": uri.clone() }),
			)
			.await
		{
			Ok(Some(Editor)) => Ok(Some(Editor)),

			Ok(None) | Err(_) => {
				Ok(Some(serde_json::json!({
					"notebook": { "uri": uri },
					"uri": uri,
				})))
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
