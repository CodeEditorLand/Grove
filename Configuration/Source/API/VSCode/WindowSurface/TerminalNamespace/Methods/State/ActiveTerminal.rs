//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::State::ActiveTerminal: Get the active terminal
//!
//! ## Contract
//!
//! - Get the active terminal.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceTerminalNamespace {

	/// Get the active terminal.
	pub async fn ActiveTerminal(
		&self,
	) -> Result<Option<serde_json::Value>, String> {
		match self
			.Request("terminal:activeTerminal", serde_json::json!({}))
			.await
		{
			Ok(serde_json::Value::Null) => Ok(None),

			Ok(Value) => Ok(Some(Value)),

			Err(_) => Ok(self.LocalTerminals().into_iter().last()),
		}
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
		WindowSurface::TerminalNamespace::WindowSurfaceTerminalNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
