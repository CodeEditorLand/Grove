//! # VSCode::WorkspaceSurface::WorkspaceConfiguration::Methods::Accessors::Get: get a configuration value from the cache (sync); refuses a key the cache does not hold
//!
//! ## Contract
//!
//! - get a configuration value from the cache (sync); refuses a key the cache
//!   does not hold.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspaceConfiguration {
	/// Get a configuration value from the cache (sync); refuses a key the cache
	/// does not hold. Use `Refresh` or `Prime` to fill the cache.
	pub fn get<T: serde::de::DeserializeOwned>(
		&self,

		key: String,
	) -> Result<T, String> {
		let Full = self.Full_Key(&key);

		match {
			let Cache = self
				.cache
				.read()
				.map_err(|_| "Configuration cache poisoned".to_string())?;

			Cache.get(&Full).or_else(|| Cache.get(&key)).cloned()
		} {
			Some(Value) => {
				serde_json::from_value(Value).map_err(|e| {
					format!(
						"Configuration value for '{}' does not deserialize: {}",
						Full, e
					)
				})
			},

			None => Err(format!("Configuration key not loaded: {}", Full)),
		}
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::WorkspaceSurface::WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
