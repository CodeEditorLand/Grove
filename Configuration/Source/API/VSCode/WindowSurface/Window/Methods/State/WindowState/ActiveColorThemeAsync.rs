//! # VSCode::WindowSurface::Window::Methods::State::WindowState::ActiveColorThemeAsync: Fetch the active color theme from the host and cache it
//!
//! ## Contract
//!
//! - Fetch the active color theme from the host and cache it.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Fetch the active color theme from the host and cache it.
	///
	/// Reads `themes:getActive` (`{ id, kind, label, type }`); when that is
	/// unavailable it falls back to `nativeHost:getColorScheme`
	/// (`{ dark, highContrast }`). Both replies are normalised to the
	/// `{ id, kind, kindName, label, semanticHighlighting, type }` shape.
	pub async fn ActiveColorThemeAsync(
		&self,
	) -> Result<serde_json::Value, String> {
		let Reply =
			self.Request("themes:getActive", serde_json::json!({})).await;

		let Theme = match Reply {
			Ok(Some(Value)) if Value.is_object() => {
				let Object = Value.as_object();

				let KindName = Object
					.and_then(|Object| Object.get("kind"))
					.and_then(serde_json::Value::as_str)
					.unwrap_or("dark")
					.to_string();

				let TypeNum = Object
					.and_then(|Object| Object.get("type"))
					.and_then(serde_json::Value::as_u64)
					.unwrap_or_else(|| {
						match KindName.as_str() {
							"light" => 1,
							"highContrast" => 3,
							"highContrastLight" => 4,
							_ => 2,
						}
					});

				let ID = Object
					.and_then(|Object| Object.get("id"))
					.and_then(serde_json::Value::as_str)
					.unwrap_or("Default Dark Modern")
					.to_string();

				let Label = Object
					.and_then(|Object| Object.get("label"))
					.and_then(serde_json::Value::as_str)
					.unwrap_or(ID.as_str())
					.to_string();

				serde_json::json!({
					"id": ID,
					"kind": TypeNum,
					"kindName": KindName,
					"label": Label,
					"semanticHighlighting": Object
						.and_then(|Object| Object.get("semanticHighlighting"))
						.and_then(serde_json::Value::as_bool)
						.unwrap_or(false),
					"type": TypeNum,
				})
			},

			_ => {
				let Scheme = self
					.Request("nativeHost:getColorScheme", serde_json::json!({}))
					.await?;

				let Object =
					Scheme.as_ref().and_then(serde_json::Value::as_object);

				let Dark = Object
					.and_then(|Object| Object.get("dark"))
					.and_then(serde_json::Value::as_bool)
					.unwrap_or(true);

				let (KindName, TypeNum) = if Object
					.and_then(|Object| Object.get("highContrast"))
					.and_then(serde_json::Value::as_bool)
					.unwrap_or(false)

				{
					("highContrast", 3)
				} else if Dark {
					("dark", 2)
				} else {
					("light", 1)
				};

				serde_json::json!({
					"id": "Default Dark Modern",
					"kind": TypeNum,
					"kindName": KindName,
					"label": "Default Dark Modern",
					"semanticHighlighting": false,
					"type": TypeNum,
				})
			},
		};

		self.PrimeActiveColorTheme(Theme.clone());

		Ok(Theme)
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
