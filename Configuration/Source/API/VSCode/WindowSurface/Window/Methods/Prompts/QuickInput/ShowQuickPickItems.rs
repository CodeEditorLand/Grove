//! # VSCode::WindowSurface::Window::Methods::Prompts::QuickInput::ShowQuickPickItems: Show a quick-pick list of item objects and return the selected item
//!
//! ## Contract
//!
//! - Show a quick-pick list of item objects and return the selected item.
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
	/// Show a quick-pick list of item objects and return the selected item.
	///
	/// Sends `quickInput:showQuickPick` with the positional `[items, options]`
	/// shape Mountain's handler reads. A `canPickMany` reply arrives as an
	/// array and is returned unchanged; a single selection arrives as a
	/// string, object or `null`.
	pub async fn ShowQuickPickItems(
		&self,

		items:Vec<serde_json::Value>,

		options:Option<serde_json::Value>,
	) -> Result<Option<serde_json::Value>, String> {
		let Options = options.unwrap_or_else(|| serde_json::json!({}));

		match self
			.Request(
				"quickInput:showQuickPick",
				serde_json::json!([items, Options]),
			)
			.await?
		{
			Some(serde_json::Value::Null) | None => Ok(None),

			Some(Value) => Ok(Some(Value)),
		}
	}
}
