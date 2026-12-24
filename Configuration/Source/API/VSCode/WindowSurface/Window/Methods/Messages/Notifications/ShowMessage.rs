//! # VSCode::WindowSurface::Window::Methods::Messages::Notifications::ShowMessage: Show a notification with optional action items, sending the positional `[message, severity, actions]` shape Mountain's `notification:show` handler reads. The reply is the notification id when the host returned one, else `"OK"`
//!
//! ## Contract
//!
//! - Show a notification with optional action items, sending the positional `[message, severity, actions]` shape Mountain's `notification:show` handler reads. The reply is the notification id when the host returned one, else `"OK"`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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
		let Actions = items.unwrap_or_else(|| serde_json::json!([]));

		match self
			.Request(
				"notification:show",
				serde_json::json!([message, severity, Actions]),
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
