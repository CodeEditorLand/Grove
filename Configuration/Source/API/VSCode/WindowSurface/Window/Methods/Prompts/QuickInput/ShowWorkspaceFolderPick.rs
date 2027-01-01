//! # VSCode::WindowSurface::Window::Methods::Prompts::QuickInput::ShowWorkspaceFolderPick: Show a workspace-folder picker and return the chosen folder
//!
//! ## Contract
//!
//! - Show a workspace-folder picker and return the chosen folder.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Show a workspace-folder picker and return the chosen folder.
	pub async fn ShowWorkspaceFolderPick(
		&self,

		options:serde_json::Value,
	) -> Result<Option<serde_json::Value>, String> {
		self.Request(
			"quickInput:showWorkspaceFolderPick",

			serde_json::json!({ "options": options }),
		)
		.await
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
