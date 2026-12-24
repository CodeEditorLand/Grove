//! # VSCode::WindowSurface::Window::Methods::Prompts::QuickInput::ShowInputBox: Show an input box and return the entered value, or `None` when no UI round-trip is available
//!
//! ## Contract
//!
//! - Show an input box and return the entered value, or `None` when no UI round-trip is available.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Show an input box and return the entered value, or `None` when no UI
	/// round-trip is available.
	pub async fn ShowInputBox(
		&self,

		prompt:String,
	) -> Result<Option<String>, String> {
		self.ShowInputBoxWithOptions(prompt, None).await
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
