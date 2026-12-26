//! # VSCode::WindowSurface::Window::Methods::Messages::Notifications::ShowInformationMessage: Show an information message
//!
//! ## Contract
//!
//! - Show an information message
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Show an information message
	pub async fn ShowInformationMessage(
		&self,

		message:String,
	) -> Result<String, String> {
		self.ShowMessage("info", &message, None).await
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
			Registration,
		},
		WindowSurface::{
			OutputChannel::Struct as OutputChannel,
			TerminalNamespace::Struct as TerminalNamespace,
			WebviewNamespace::Struct as WebviewNamespace,
			Window::Struct,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
};
