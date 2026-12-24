//! # VSCode::WorkspaceSurface::WorkspaceConfiguration::Methods::Accessors::Prime: Store one value in the cache under the section-qualified key
//!
//! ## Contract
//!
//! - Store one value in the cache under the section-qualified key.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::WorkspaceSurface::WorkspaceConfiguration::Struct;

use std::sync::{Arc, RwLock};

use bbtree::unsync::BBTreeMap;
use serde_json;

use crate::Transport::Strategy::Transport::Enum as Transport;

impl Struct {
	/// Store one value in the cache under the section-qualified key.
	pub fn Prime(&self, key:String, value:serde_json::Value) {
		let Full = self.Full_Key(&key);

		if let Ok(mut Cache) = self.cache.write() {
			let _ = Cache.insert(Full, value);
		}
	}
}
