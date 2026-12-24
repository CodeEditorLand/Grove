//! # VSCode::WindowSurface::Window::Methods::Messages::Notifications::ShowWarningMessage: Show a warning message
//!
//! ## Contract
//!
//! - Show a warning message
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Show a warning message
	pub async fn ShowWarningMessage(
		&self,

		message:String,
	) -> Result<String, String> {
		self.ShowMessage("warning", &message, None).await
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
