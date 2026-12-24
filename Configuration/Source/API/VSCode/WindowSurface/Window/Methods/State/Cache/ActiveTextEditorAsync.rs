//! # VSCode::WindowSurface::Window::Methods::State::Cache::ActiveTextEditorAsync: Fetch the active editor from Mountain and cache it
//!
//! ## Contract
//!
//! - Fetch the active editor from Mountain and cache it.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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
