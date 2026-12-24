//! # Host::Extension::ExtensionManager::Methods::Accessors::Stats: Get extension manager statistics
//!
//! ## Contract
//!
//! - Get extension manager statistics.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Get extension manager statistics
	pub async fn stats(&self) -> ExtensionStats {
		self.stats.read().await.clone()
	}
}

use crate::Host::Extension::ExtensionManager::Struct;

use crate::Host::Extension::ExtensionManager::Contract::ExtensionStats::Struct as ExtensionStats;

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use bbtree::BBTreeMap;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	Host::Configuration::Config::Struct as HostConfig,
	WASM::Engine::Runtime::Struct as WASMRuntime,
	dev_log,
};
