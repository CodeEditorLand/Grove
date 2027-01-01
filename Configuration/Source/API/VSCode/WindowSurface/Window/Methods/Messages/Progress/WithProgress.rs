//! # VSCode::WindowSurface::Window::Methods::Messages::Progress::WithProgress: Forward one `window:withProgress` notification
//!
//! ## Contract
//!
//! - Forward one `window:withProgress` notification.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Forward one `window:withProgress` notification.
	pub fn WithProgress(
		&self,

		options:serde_json::Value,
	) -> Result<(), String> {
		self.Notify(
			"window:withProgress",

			serde_json::json!({ "options": options }),
		);

		Ok(())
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
