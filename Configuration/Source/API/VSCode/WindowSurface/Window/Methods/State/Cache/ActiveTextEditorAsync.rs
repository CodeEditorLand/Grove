//! # VSCode::WindowSurface::Window::Methods::State::Cache::ActiveTextEditorAsync: Fetch the active editor from Mountain and cache it
//!
//! ## Contract
//!
//! - Fetch the active editor from Mountain and cache it.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Fetch the active editor from Mountain and cache it.
	pub async fn ActiveTextEditorAsync(
		&self,
	) -> Result<Option<serde_json::Value>, String> {
		let reply = match self
			.Request("window:activeTextEditor", serde_json::json!({}))
			.await
		{
			Ok(reply) => reply,

			Err(_) => return Ok(self.ActiveTextEditor()),
		};

		self.PrimeActiveTextEditor(reply.clone());

		Ok(reply)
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
