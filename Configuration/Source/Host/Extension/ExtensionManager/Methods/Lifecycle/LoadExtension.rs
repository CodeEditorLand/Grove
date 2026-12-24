//! # Host::Extension::ExtensionManager::Methods::Lifecycle::LoadExtension: Load an extension from a path
//!
//! ## Contract
//!
//! - Load an extension from a path.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Load an extension from a path
	pub async fn LoadExtension(&self, path:&PathBuf) -> Result<String> {
		dev_log!("extensions", "Loading extension from: {:?}", path);

		// Validate path
		G!(Guard(
			path.exists(),
			anyhow::anyhow!("Extension path does not exist: {:?}", path)
		));

		// Parse manifest
		let manifest = self.ParseManifest(path).await?;

		let extension_id = self.ExtractExtensionID(&manifest)?;

		// Check if extension is already loaded
		if self.extensions.contains_key(&extension_id) {
			dev_log!(
				"extensions",
				"warn: extension already loaded: {}",
				extension_id
			);

			return Ok(extension_id);
		}

		// Determine extension type
		let extension_type = self.DetermineExtensionType(path, &manifest)?;

		// Read the manifest fields before it moves into the info record.
		let publisher =
			G!(manifest |> Key("publisher") |> Texted |> Or("") |> Genic);

		let version =
			G!(manifest |> Key("version") |> Texted |> Or("0.0.0") |> Genic);

		// Create extension info
		let extension_info = ExtensionInfo {
			activated_at:None,

			activation_events:self.ExtractActivationEvents(&manifest),

			capabilities:self.ExtractCapabilities(&manifest),

			dependencies:self.ExtractDependencies(&manifest),

			description:G!(manifest |> Key("description") |> Texted |> Or("") |> Genic),

			display_name:G!(manifest |> Key("displayName") |> Texted |> Or("") |> Genic),

			entry_point:path.join(G!(Texted(
				manifest,
				"main",
				"dist/extension.js"
			))),

			extension_type,

			id:extension_id.clone(),

			loaded_at:G!(Since(std::time::SystemTime::now())),

			manifest,

			path:path.clone(),

			publisher,

			state:ExtensionState::Loaded,

			version,
		};

		// Register extension
		let _ = self.extensions.insert(extension_id.clone(), extension_info);

		// Update statistics
		let mut stats = self.stats.write().await;

		stats.total_loaded += 1;

		dev_log!(
			"extensions",
			"Extension loaded successfully: {}",
			extension_id
		);

		Ok(extension_id)
	}
}

use crate::Host::Extension::ExtensionManager::Struct;

use crate::Host::Extension::ExtensionManager::Contract::ExtensionInfo::Struct as ExtensionInfo;
use crate::Host::Extension::ExtensionManager::Contract::ExtensionState::Enum as ExtensionState;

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
