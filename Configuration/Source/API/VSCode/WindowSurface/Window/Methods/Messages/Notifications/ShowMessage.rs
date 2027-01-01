//! # VSCode::WindowSurface::Window::Methods::Messages::Notifications::ShowMessage: Show a notification with optional action items, sending the positional `[message, severity, actions]` shape Mountain's `notification:show` handler reads. The reply is the notification id when the host returned one, else `"OK"`
//!
//! ## Contract
//!
//! - Show a notification with optional action items, sending the positional
//!   `[message, severity, actions]` shape Mountain's `notification:show`
//!   handler reads. The reply is the notification id when the host returned
//!   one, else `"OK"`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Show a notification with optional action items, sending the positional
	/// `[message, severity, actions]` shape Mountain's `notification:show`
	/// handler reads. The reply is the notification id when the host returned
	/// one, else `"OK"`.
	pub async fn ShowMessage(
		&self,

		severity:&str,

		message:&str,

		items:Option<serde_json::Value>,
	) -> Result<String, String> {
		match self
			.Request(
				"notification:show",

				serde_json::json!([
					message,

					severity,

					items.unwrap_or_else(|| serde_json::json!([]))
				]),
			)
			.await?
		{
			Some(serde_json::Value::String(ID)) => Ok(ID),

			Some(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("id")
					.and_then(serde_json::Value::as_str)
					.unwrap_or("OK")
					.to_string())
			},

			_ => Ok("OK".to_string()),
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
