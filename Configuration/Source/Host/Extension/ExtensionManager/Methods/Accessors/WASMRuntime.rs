//! # Host::Extension::ExtensionManager::Methods::Accessors::WASMRuntime: Get a reference to the underlying WASM runtime
//!
//! ## Contract
//!
//! - Get a reference to the underlying WASM runtime.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionManager {

	/// Get a reference to the underlying WASM runtime
	pub fn WASMRuntime(&self) -> &Arc<WASMRuntime> { &self.wasm_runtime }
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
