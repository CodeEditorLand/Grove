//! # VSCode::WindowSurface::Window::Methods::Prompts::QuickInput::ShowInputBox: Show an input box and return the entered value, or `None` when no UI round-trip is available
//!
//! ## Contract
//!
//! - Show an input box and return the entered value, or `None` when no UI
//!   round-trip is available.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Show an input box and return the entered value, or `None` when no UI
	/// round-trip is available.
	pub async fn ShowInputBox(
		&self,

		prompt:String,
	) -> Result<Option<String>, String> {
		self.ShowInputBoxWithOptions(prompt, None).await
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
