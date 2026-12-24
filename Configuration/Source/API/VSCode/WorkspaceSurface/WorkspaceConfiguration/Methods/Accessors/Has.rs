//! # VSCode::WorkspaceSurface::WorkspaceConfiguration::Methods::Accessors::Has: Check if a key exists in the cache (section-qualified key or bare key)
//!
//! ## Contract
//!
//! - Check if a key exists in the cache (section-qualified key or bare key).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Check if a key exists in the cache (section-qualified key or bare key).
	pub fn has(&self, key:String) -> bool {
		let Full = self.Full_Key(&key);

		self.cache
			.read()
			.map(|Cache| Cache.contains_key(&Full) || Cache.contains_key(&key))
			.unwrap_or(false)
	}
}

use crate::API::VSCode::WorkspaceSurface::WorkspaceConfiguration::Struct;

use std::sync::{Arc, RwLock};

use bbtree::unsync::BBTreeMap;
use serde_json;

use crate::Transport::Strategy::Transport::Enum as Transport;
