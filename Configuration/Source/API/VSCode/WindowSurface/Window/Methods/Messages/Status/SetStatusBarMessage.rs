//! # VSCode::WindowSurface::Window::Methods::Messages::Status::SetStatusBarMessage: Show a status-bar message and return a disposable that clears it
//!
//! ## Contract
//!
//! - Show a status-bar message and return a disposable that clears it.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Show a status-bar message and return a disposable that clears it.
	pub fn SetStatusBarMessage(
		&self,

		text:&str,

		timeout_ms:Option<u64>,
	) -> Disposable {
		self.Notify(
			"window:setStatusBarMessage",

			serde_json::json!({ "text": text, "timeout": timeout_ms }),
		);

		let transport = self.transport.clone();

		let text = text.to_string();

		Disposable::WithCallback(Box::new(move || {
			if let Some(Transport) = &transport {
				Self::Send(
					Transport,

					"window:clearStatusBarMessage",

					serde_json::json!({ "text": text }),
				);
			}
		}))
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
