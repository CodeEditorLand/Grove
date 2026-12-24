//! # VSCode::WindowSurface::Window::Methods::Prompts::QuickInput::ShowWorkspaceFolderPick: Show a workspace-folder picker and return the chosen folder
//!
//! ## Contract
//!
//! - Show a workspace-folder picker and return the chosen folder.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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
