//! # Host::Extension::ExtensionManager::Methods::Lifecycle::UnloadExtension: unload an extension: refuses an unknown id and decrements `stats.total_loaded` for the removed entry
//!
//! ## Contract
//!
//! - unload an extension: refuses an unknown id and decrements
//!   `stats.total_loaded` for the removed entry.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionManager {
	/// Unload an extension: refuses an unknown id and decrements
	/// `stats.total_loaded` for the removed entry.
	pub async fn UnloadExtension(&self, extension_id: &str) -> Result<()> {
		dev_log!("extensions", "Unloading extension: {}", extension_id);

		if self.extensions.remove(extension_id).is_none() {
			return Err(anyhow::anyhow!(
				"Extension not loaded: {}",
				extension_id
			));
		}

		let mut Stats = self.stats.write().await;

		Stats.Body.total_loaded = Stats.Body.total_loaded.saturating_sub(1);

		dev_log!("extensions", "Extension unloaded: {}", extension_id);

		Ok(())
	}
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	Host::{
		Configuration::Config::ConfigurationConfiguration as HostConfig,
		Extension::ExtensionManager::ExtensionExtensionManager,
	},
	WASM::Engine::Runtime::EngineRuntime as WASMRuntime,
	dev_log,
};
