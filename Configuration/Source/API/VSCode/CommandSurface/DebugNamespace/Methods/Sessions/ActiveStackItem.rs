//! # VSCode::CommandSurface::DebugNamespace::Methods::Sessions::ActiveStackItem: Get the active debug stack item
//!
//! ## Contract
//!
//! - Get the active debug stack item.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {

	/// Get the active debug stack item.
	pub async fn ActiveStackItem(
		&self,
	) -> Result<Option<serde_json::Value>, String> {
		self.Request("debug:activeStackItem", serde_json::json!({})).await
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
