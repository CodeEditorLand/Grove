//! # VSCode::WorkspaceSurface::WorkspaceConfiguration::Methods::Accessors::Snapshot: Snapshot the cached section values as a JSON object
//!
//! ## Contract
//!
//! - Snapshot the cached section values as a JSON object.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Snapshot the cached section values as a JSON object.
	pub fn Snapshot(&self) -> serde_json::Value {
		serde_json::Value::Object(
			self.cache
				.read()
				.map(|Cache| {
					Cache
						.iter()
						.map(|(Key, Value)| (Key.clone(), Value.clone()))
						.collect::<serde_json::Map<String, serde_json::Value>>()
				})
				.unwrap_or_default(),
		)
	}
}

use crate::API::VSCode::WorkspaceSurface::WorkspaceConfiguration::Struct;

use std::sync::{Arc, RwLock};

use bbtree::unsync::BBTreeMap;
use serde_json;

use crate::Transport::Strategy::Transport::Enum as Transport;
