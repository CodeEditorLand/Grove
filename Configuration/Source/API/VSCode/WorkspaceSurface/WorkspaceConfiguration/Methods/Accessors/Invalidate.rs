//! # VSCode::WorkspaceSurface::WorkspaceConfiguration::Methods::Accessors::Invalidate: Drop any cached value for `key` (section-qualified and bare) so later
//!
//! ## Contract
//!
//! - Drop any cached value for `key` (section-qualified and bare) so later.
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
	/// Drop any cached value for `key` (section-qualified and bare) so later
	/// synchronous reads do not serve a stale value.
	pub(in crate::API::VSCode::WorkspaceSurface::WorkspaceConfiguration) fn Invalidate(&self, key:&str) {
		let Full = self.Full_Key(key);

		if let Ok(mut Cache) = self.cache.write() {
			let _ = Cache.remove(&Full);

			if Full != key {
				let _ = Cache.remove(key);
			}
		}
	}
}
