//! # Host::Extension::ExtensionManager::Methods::Discovery::ParseManifest: Parse extension manifest
//!
//! ## Contract
//!
//! - Parse extension manifest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionManager {

	/// Parse extension manifest
	///
	/// Async so the read uses the caller's tokio reactor: a nested runtime
	/// would panic on a reactor thread ("Cannot block the current thread from
	/// within a runtime").
	pub(in crate::Host::Extension::ExtensionManager) async fn ParseManifest(
		&self,

		path:&Path,
	) -> Result<serde_json::Value> {
		let manifest_path = path.join("package.json");

		let alt_manifest_path = path.join("manifest.json");

		let manifest_content = if manifest_path.exists() {
			tokio::fs::read_to_string(&manifest_path)
				.await
				.context("Failed to read package.json")?
		} else if alt_manifest_path.exists() {
			tokio::fs::read_to_string(&alt_manifest_path)
				.await
				.context("Failed to read manifest.json")?
		} else {
			return Err(anyhow::anyhow!("No manifest found in extension path"));
		};

		Ok({
			let Eliminated:serde_json::Value =
				serde_json::from_str(&manifest_content)
					.context("Failed to parse manifest")?;

			Eliminated
		})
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
