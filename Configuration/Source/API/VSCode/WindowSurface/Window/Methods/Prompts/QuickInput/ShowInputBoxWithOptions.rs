//! # VSCode::WindowSurface::Window::Methods::Prompts::QuickInput::ShowInputBoxWithOptions: Show an input box with the full VS Code options object
//!
//! ## Contract
//!
//! - Show an input box with the full VS Code options object.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Show an input box with the full VS Code options object.
	///
	/// Sends `quickInput:showInputBox` with one merged options argument
	/// (`prompt` plus `placeholder`, `password`, `value`, `title`), the shape
	/// Mountain's handler reads.
	pub async fn ShowInputBoxWithOptions(
		&self,

		prompt:String,

		options:Option<serde_json::Value>,
	) -> Result<Option<String>, String> {
		let mut Options = match options {
			Some(serde_json::Value::Object(Object)) => Object,

			_ => serde_json::Map::new(),
		};

		let _ = Options.insert("prompt".to_string(), serde_json::json!(prompt));

		match self
			.Request(
				"quickInput:showInputBox",

				serde_json::Value::Object(Options),
			)
			.await?
		{
			Some(serde_json::Value::String(Value)) => Ok(Some(Value)),

			Some(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("value")
					.or_else(|| Object.get("text"))
					.and_then(serde_json::Value::as_str)
					.map(String::from))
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
