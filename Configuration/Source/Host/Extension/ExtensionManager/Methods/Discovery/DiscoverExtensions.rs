//! # Host::Extension::ExtensionManager::Methods::Discovery::DiscoverExtensions: Discover extensions in configured paths
//!
//! ## Contract
//!
//! - Discover extensions in configured paths.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

impl Struct {
	/// Discover extensions in configured paths
	pub async fn DiscoverExtensions(&self) -> Result<Vec<PathBuf>> {
		dev_log!("extensions", "Discovering extensions in configured paths");

		let mut extensions = Vec::new();

		for discovery_path in &self.config.discovery_paths {
			match self.DiscoverInPath(discovery_path).await {
				Ok(mut found) => extensions.append(&mut found),

				Err(e) => {
					dev_log!(
						"extensions",
						"warn: failed to discover extensions in {}: {}",
						discovery_path,
						e
					);
				},
			}
		}

		dev_log!("extensions", "Discovered {} extensions", extensions.len());

		Ok(extensions)
	}
}
