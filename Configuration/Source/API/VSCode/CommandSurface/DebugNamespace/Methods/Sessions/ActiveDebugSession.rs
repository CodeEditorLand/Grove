//! # VSCode::CommandSurface::DebugNamespace::Methods::Sessions::ActiveDebugSession: Get the active debug session
//!
//! ## Contract
//!
//! - Get the active debug session.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {

	/// Get the active debug session.
	pub async fn ActiveDebugSession(
		&self,
	) -> Result<Option<serde_json::Value>, String> {
		self.Request("debug:activeDebugSession", serde_json::json!({})).await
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
