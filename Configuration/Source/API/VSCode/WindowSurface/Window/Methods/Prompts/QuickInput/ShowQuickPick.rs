//! # VSCode::WindowSurface::Window::Methods::Prompts::QuickInput::ShowQuickPick: Show a quick-pick list and return the selected item, or `None` when no UI round-trip is available
//!
//! ## Contract
//!
//! - Show a quick-pick list and return the selected item, or `None` when no UI
//!   round-trip is available.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {
	/// Show a quick-pick list and return the selected item, or `None` when no
	/// UI round-trip is available.
	pub async fn ShowQuickPick(
		&self,

		items: Vec<String>,
	) -> Result<Option<String>, String> {
		let Values: Vec<serde_json::Value> =
			items.into_iter().map(serde_json::Value::String).collect();

		match self.ShowQuickPickItems(Values, None).await? {
			Some(serde_json::Value::String(Item)) => Ok(Some(Item)),

			Some(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("label")
					.or_else(|| Object.get("value"))
					.and_then(serde_json::Value::as_str)
					.map(String::from))
			},

			Some(serde_json::Value::Array(Items)) => {
				Ok(Items.into_iter().find_map(|Item| {
					match Item {
						serde_json::Value::String(Label) => Some(Label),

						serde_json::Value::Object(Object) => {
							Object
								.get("label")
								.or_else(|| Object.get("value"))
								.and_then(serde_json::Value::as_str)
								.map(String::from)
						},

						_ => None,
					}
				}))
			},

			_ => Ok(None),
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
