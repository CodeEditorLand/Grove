//! # VSCode::CommandSurface::DebugNamespace::Methods::Sessions::AsDebugSourceURI: Convert a debug source to a URI
//!
//! ## Contract
//!
//! - Convert a debug source to a URI.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {

	/// Convert a debug source to a URI.
	pub async fn AsDebugSourceURI(
		&self,

		Source:serde_json::Value,
	) -> Result<Option<String>, String> {
		match self
			.Request(
				"debug:asDebugSourceUri",

				serde_json::json!({ "source": Source }),
			)
			.await?
		{
			Some(serde_json::Value::String(URI)) => Ok(Some(URI)),

			Some(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("uri")
					.or_else(|| Object.get("path"))
					.and_then(serde_json::Value::as_str)
					.map(String::from))
			},

			_ => Ok(None),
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
