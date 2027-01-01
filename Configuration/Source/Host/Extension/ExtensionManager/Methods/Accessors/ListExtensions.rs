//! # Host::Extension::ExtensionManager::Methods::Accessors::ListExtensions: List all loaded extensions
//!
//! ## Contract
//!
//! - List all loaded extensions.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionManager {

	/// List all loaded extensions
	pub async fn ListExtensions(&self) -> Vec<String> {
		self.extensions
			.range_cloned::<String, _>(..)
			.map(|(ID, _)| ID)
			.collect()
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
