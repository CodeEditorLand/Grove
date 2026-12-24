//! # VSCode::WindowSurface::Window::Methods::Prompts::Dialogs::ShowOpenDialog: Show an open dialog and return the chosen paths, or an empty list when no UI round-trip is available
//!
//! ## Contract
//!
//! - Show an open dialog and return the chosen paths, or an empty list when no UI round-trip is available.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Show an open dialog and return the chosen paths, or an empty list when
	/// no UI round-trip is available.
	pub async fn ShowOpenDialog(
		&self,

		options:serde_json::Value,
	) -> Result<Vec<String>, String> {
		match self.Request("dialog:showOpenDialog", options).await? {
			Some(serde_json::Value::Array(Items)) => {
				Ok(Items
					.into_iter()
					.filter_map(|Item| Item.as_str().map(String::from))
					.collect())
			},

			Some(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("paths")
					.and_then(serde_json::Value::as_array)
					.map(|Items| {
						Items
							.iter()
							.filter_map(|Item| Item.as_str().map(String::from))
							.collect()
					})
					.unwrap_or_default())
			},

			_ => Ok(Vec::new()),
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
