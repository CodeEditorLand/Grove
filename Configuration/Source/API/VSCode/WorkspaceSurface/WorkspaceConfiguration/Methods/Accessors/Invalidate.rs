//! # VSCode::WorkspaceSurface::WorkspaceConfiguration::Methods::Accessors::Invalidate: drop any cached value for `key` (section-qualified and bare) so later synchronous reads do not serve a stale value
//!
//! ## Contract
//!
//! - drop any cached value for `key` (section-qualified and bare) so later
//!   synchronous reads do not serve a stale value.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspaceConfiguration {
	/// Drop any cached value for `key` (section-qualified and bare) so later
	/// synchronous reads do not serve a stale value.
	pub(in crate::API::VSCode::WorkspaceSurface::WorkspaceConfiguration) fn Invalidate(
		&self,

		key: &str,
	) {
		let Full = self.Full_Key(key);

		if let Ok(mut Cache) = self.cache.write() {
			let _ = Cache.remove(&Full);

			if Full != key {
				let _ = Cache.remove(key);
			}
		}
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::WorkspaceSurface::WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
