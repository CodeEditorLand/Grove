//! # Host::Extension::ExtensionManager::Methods::Discovery::DiscoverInPath: Discover extensions in a specific path
//!
//! ## Contract
//!
//! - Discover extensions in a specific path.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionManager {

	/// Discover extensions in a specific path
	pub(in crate::Host::Extension::ExtensionManager) async fn DiscoverInPath(
		&self,

		path:&str,
	) -> Result<Vec<PathBuf>> {
		let path = PathBuf::from(shellexpand::tilde(path).as_ref());

		if !path.exists() {
			return Ok(Vec::new());
		}

		let mut extensions = Vec::new();

		// Read directory entries
		let mut entries = tokio::fs::read_dir(&path)
			.await
			.context(format!("Failed to read directory: {:?}", path))?;

		while let Some(entry) = entries.next_entry().await? {
			let entry_path = entry.path();

			// Skip if not a directory
			if !entry_path.is_dir() {
				continue;
			}

			// Check for package.json or manifest.json
			let manifest_path = entry_path.join("package.json");

			let alt_manifest_path = entry_path.join("manifest.json");

			if manifest_path.exists() || alt_manifest_path.exists() {
				extensions.push(entry_path.clone());

				dev_log!(
					"extensions",

					"Discovered extension: {:?}",

					entry_path
				);
			}
		}

		// `read_dir` yields entries in filesystem order; sort so the discovered
		// list is stable across filesystems and operating systems.
		extensions.sort();

		Ok(extensions)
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
