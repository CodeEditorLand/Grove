//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Operations::Terminals: Get all terminals
//!
//! ## Contract
//!
//! - Get all terminals.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceTerminalNamespace {

	/// Get all terminals.
	pub async fn Terminals(&self) -> Result<Vec<serde_json::Value>, String> {
		match self.Request("terminal:terminals", serde_json::json!({})).await {
			Ok(serde_json::Value::Array(Items)) => Ok(Items),

			Ok(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("terminals")
					.and_then(serde_json::Value::as_array)
					.cloned()
					.unwrap_or_default())
			},

			_ => Ok(self.LocalTerminals()),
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
