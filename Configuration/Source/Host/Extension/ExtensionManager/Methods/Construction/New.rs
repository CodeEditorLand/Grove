//! # Host::Extension::ExtensionManager::Methods::Construction::New: Create a new extension manager
//!
//! ## Contract
//!
//! - Create a new extension manager.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Create a new extension manager
	pub fn new(wasm_runtime:Arc<WASMRuntime>, config:HostConfig) -> Self {
		Self {
			config,

			extensions:Arc::new(BBTreeMap::new()),

			stats:Arc::new(RwLock::new(ExtensionStats::default())),

			wasm_runtime,
		}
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
