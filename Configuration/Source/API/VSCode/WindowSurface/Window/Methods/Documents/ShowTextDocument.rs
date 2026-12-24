//! # VSCode::WindowSurface::Window::Methods::Documents::ShowTextDocument: Open the text document at `uri` and return the editor description
//!
//! ## Contract
//!
//! - Open the text document at `uri` and return the editor description.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Open the text document at `uri` and return the editor description.
	pub async fn ShowTextDocument(
		&self,

		uri:String,
	) -> Result<Option<serde_json::Value>, String> {
		if self.transport.is_none() {
			return Ok(None);
		}

		self.ShowTextDocumentWithOptions(uri, None).await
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
