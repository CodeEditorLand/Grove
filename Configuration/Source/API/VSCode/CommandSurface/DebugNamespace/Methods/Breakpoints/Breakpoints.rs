//! # VSCode::CommandSurface::DebugNamespace::Methods::Breakpoints::Breakpoints: Get the current breakpoints
//!
//! ## Contract
//!
//! - Get the current breakpoints.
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
