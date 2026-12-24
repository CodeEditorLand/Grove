//! # VSCode::WindowSurface::Window::Methods::Messages::Notifications::ShowErrorMessage: Show an error message
//!
//! ## Contract
//!
//! - Show an error message
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Show an error message
	pub async fn ShowErrorMessage(
		&self,

		message:String,
	) -> Result<String, String> {
		self.ShowMessage("error", &message, None).await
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
