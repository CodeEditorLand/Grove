//! # Host::Extension::ExtensionManager::Methods::Accessors::Stats: Get extension manager statistics
//!
//! ## Contract
//!
//! - Get extension manager statistics.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionManager {
	/// Get extension manager statistics
	pub async fn stats(&self) -> ExtensionStatsRow {
		self.stats.read().await.clone()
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
		Extension::ExtensionManager::{
			Contract::ExtensionStats::{
				ContractExtensionStats as ExtensionStats,
				ExtensionStatsRow,
			},
			ExtensionExtensionManager,
		},
	},
	WASM::Engine::Runtime::EngineRuntime as WASMRuntime,
	dev_log,
};
