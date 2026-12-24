//! # VSCode::WindowSurface::Window::Methods::Prompts::Dialogs::ShowSaveDialog: Show a save dialog and return the chosen path, or `None` when no UI round-trip is available
//!
//! ## Contract
//!
//! - Show a save dialog and return the chosen path, or `None` when no UI round-trip is available.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Show a save dialog and return the chosen path, or `None` when no UI
	/// round-trip is available.
	pub async fn ShowSaveDialog(
		&self,

		options:serde_json::Value,
	) -> Result<Option<String>, String> {
		match self.Request("dialog:showSaveDialog", options).await? {
			Some(serde_json::Value::String(Path)) => Ok(Some(Path)),

			Some(serde_json::Value::Object(Object)) => {
				if Object
					.get("canceled")
					.and_then(serde_json::Value::as_bool)
					.unwrap_or(false)
				{
					return Ok(None);
				}

				Ok(Object
					.get("path")
					.or_else(|| Object.get("fsPath"))
					.or_else(|| Object.get("filePath"))
					.and_then(serde_json::Value::as_str)
					.map(String::from))
			},

			_ => Ok(None),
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
