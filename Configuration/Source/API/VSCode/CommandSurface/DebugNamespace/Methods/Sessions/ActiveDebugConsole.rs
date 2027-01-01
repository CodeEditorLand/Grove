//! # VSCode::CommandSurface::DebugNamespace::Methods::Sessions::ActiveDebugConsole: Get the active debug console
//!
//! ## Contract
//!
//! - Get the active debug console.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {

	/// Get the active debug console.
	pub async fn ActiveDebugConsole(
		&self,
	) -> Result<Option<serde_json::Value>, String> {
		self.Request("debug:activeDebugConsole", serde_json::json!({})).await
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		CommandSurface::DebugNamespace::CommandSurfaceDebugNamespace,
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
