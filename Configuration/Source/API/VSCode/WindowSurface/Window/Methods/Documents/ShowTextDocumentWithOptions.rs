//! # VSCode::WindowSurface::Window::Methods::Documents::ShowTextDocumentWithOptions: Open the text document at `uri` with editor options
//!
//! ## Contract
//!
//! - Open the text document at `uri` with editor options.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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
