//! # VSCode::WindowSurface::Window::Methods::Documents::ShowNotebookDocument: Open the notebook document at `uri` and return the editor description
//!
//! ## Contract
//!
//! - Open the notebook document at `uri` and return the editor description.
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
