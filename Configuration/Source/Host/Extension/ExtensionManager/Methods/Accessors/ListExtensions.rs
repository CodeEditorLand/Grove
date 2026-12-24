//! # Host::Extension::ExtensionManager::Methods::Accessors::ListExtensions: List all loaded extensions
//!
//! ## Contract
//!
//! - List all loaded extensions.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// List all loaded extensions
	pub async fn ListExtensions(&self) -> Vec<String> {
		self.extensions
			.range_cloned::<String, _>(..)
			.map(|(ID, _)| ID)
			.collect()
	}
}

use crate::Host::Extension::ExtensionManager::Struct;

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
