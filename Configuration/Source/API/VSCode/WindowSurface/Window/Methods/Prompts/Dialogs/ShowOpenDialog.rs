//! # VSCode::WindowSurface::Window::Methods::Prompts::Dialogs::ShowOpenDialog: Show an open dialog and return the chosen paths, or an empty list when no UI round-trip is available
//!
//! ## Contract
//!
//! - Show an open dialog and return the chosen paths, or an empty list when no
//!   UI round-trip is available.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {
	/// Show an open dialog and return the chosen paths, or an empty list when
	/// no UI round-trip is available.
	pub async fn ShowOpenDialog(
		&self,

		options: serde_json::Value,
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
