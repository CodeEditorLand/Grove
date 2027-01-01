//! # Host::Extension::ExtensionManager::Methods::Construction::New: Create a new extension manager
//!
//! ## Contract
//!
//! - Create a new extension manager.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionManager {
	/// Create a new extension manager
	pub fn new(wasm_runtime: Arc<WASMRuntime>, config: HostConfig) -> Self {
		Self {
			config,

			extensions: Arc::new(BBTreeMap::new()),

			stats: Arc::new(RwLock::new(ExtensionStatsRow::From_Body(
				String::from("Grove.ExtensionStats"),
				ExtensionStats::default(),
			))),

			wasm_runtime,
		}
	}
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use bbtree::BBTreeMap;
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
