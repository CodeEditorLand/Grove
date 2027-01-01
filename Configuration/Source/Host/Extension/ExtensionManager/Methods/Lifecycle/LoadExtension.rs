//! # Host::Extension::ExtensionManager::Methods::Lifecycle::LoadExtension: Load an extension from a path
//!
//! ## Contract
//!
//! - Load an extension from a path.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionManager {
	/// Load an extension from a path
	pub async fn LoadExtension(&self, path: &PathBuf) -> Result<String> {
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

		// `DetermineExtensionType` classifies a WASM extension by the presence
		// of `extension.wasm`, so that is its entry point unless the manifest
		// names another `main`; non-WASM extensions keep the historical
		// `dist/extension.js` default.
		let default_entry = match extension_type {
			ExtensionType::WASM => "extension.wasm",

			_ => "dist/extension.js",
		};

		// Read the manifest fields before it moves into the info record.
		let publisher =
			G!(manifest |> Key("publisher") |> Texted |> Or("") |> Genic);

		let version =
			G!(manifest |> Key("version") |> Texted |> Or("0.0.0") |> Genic);

		// Create extension info
		let extension_info = ExtensionInfoRow::From_Body(
			format!("Grove.ExtensionInfo/{extension_id}"),
			ExtensionInfo {
				activated_at: None,

				activation_events: self.ExtractActivationEvents(&manifest),

				capabilities: self.ExtractCapabilities(&manifest),

				dependencies: self.ExtractDependencies(&manifest),

				description: G!(manifest |> Key("description") |> Texted |> Or("") |> Genic),

				display_name: G!(manifest |> Key("displayName") |> Texted |> Or("") |> Genic),

				entry_point: path.join(G!(Texted(
					manifest,
					"main",
					default_entry
				))),

				extension_type,

				id: extension_id.clone(),

				loaded_at: Hosted::Time::Now_Seconds::Fn(),

				manifest,

				path: path.clone(),

				publisher,

				state: ExtensionState::Loaded,

				version,
			},
		);

		// Register extension
		let _ = self.extensions.insert(extension_id.clone(), extension_info);

		// Update statistics
		let mut stats = self.stats.write().await;

		stats.Body.total_loaded += 1;

		dev_log!(
			"extensions",
			"Extension loaded successfully: {}",
			extension_id
		);

		Ok(extension_id)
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
			Contract::{
				ExtensionInfo::{
					ContractExtensionInfoRowType as ExtensionInfo,
					ExtensionInfoRow,
				},
				ExtensionState::ContractExtensionState as ExtensionState,
				ExtensionType::ContractExtensionType as ExtensionType,
			},
			ExtensionExtensionManager,
		},
	},
	WASM::Engine::Runtime::EngineRuntime as WASMRuntime,
	dev_log,
};
