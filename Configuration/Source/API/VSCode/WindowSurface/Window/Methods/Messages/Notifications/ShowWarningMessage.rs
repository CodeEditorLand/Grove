//! # VSCode::WindowSurface::Window::Methods::Messages::Notifications::ShowWarningMessage: Show a warning message
//!
//! ## Contract
//!
//! - Show a warning message
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Show a warning message
	pub async fn ShowWarningMessage(
		&self,

		message:String,
	) -> Result<String, String> {
		self.ShowMessage("warning", &message, None).await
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
