//! # VSCode::CommandSurface::DebugNamespace::Methods::Breakpoints::Breakpoints: Get the current breakpoints
//!
//! ## Contract
//!
//! - Get the current breakpoints.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {

	/// Get the current breakpoints.
	pub async fn Breakpoints(&self) -> Result<Vec<serde_json::Value>, String> {
		match self.Request("debug:breakpoints", serde_json::json!({})).await {
			Ok(Some(serde_json::Value::Array(Items))) => Ok(Items),

			Ok(Some(serde_json::Value::Object(Object))) => {
				Ok(Object
					.get("breakpoints")
					.and_then(serde_json::Value::as_array)
					.cloned()
					.unwrap_or_default())
			},

			_ => Ok(self.LocalBreakpoints()),
		}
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
