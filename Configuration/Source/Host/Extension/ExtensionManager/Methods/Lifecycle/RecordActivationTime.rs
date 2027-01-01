//! # Host::Extension::ExtensionManager::Methods::Lifecycle::RecordActivationTime: Add one activation's measured time to `stats.total_activation_time_ms`
//!
//! ## Contract
//!
//! - Add one activation's measured time to `stats.total_activation_time_ms`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionManager {

	/// Add one activation's measured time to `stats.total_activation_time_ms`.
	pub async fn RecordActivationTime(&self, millis:u64) {
		let mut Stats = self.stats.write().await;

		Stats.Body.total_activation_time_ms =
			Stats.Body.total_activation_time_ms.saturating_add(millis);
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
