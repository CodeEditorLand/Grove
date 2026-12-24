//! # VSCode::CommandSurface::DebugNamespace::Methods::Sessions::AsDebugSourceUri: Convert a debug source to a URI
//!
//! ## Contract
//!
//! - Convert a debug source to a URI.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::CommandSurface::DebugNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};

impl Struct {
	/// Convert a debug source to a URI.
	pub async fn AsDebugSourceUri(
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
			Some(serde_json::Value::String(Uri)) => Ok(Some(Uri)),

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
