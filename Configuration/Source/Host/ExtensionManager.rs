//! # Host::ExtensionManager: extension discovery and lifecycle
//!
//! ## Contract
//!
//! - `ExtensionManagerImpl::new(<WASMRuntime>, <Config>) -> Self`: starts with
//!   an empty extension map and zeroed stats.
//! - `LoadExtension(<Path>) -> Result<String>`: requires an existing path,
//!   reads `package.json` or `manifest.json`, derives the id from
//!   `publisher.name`, and returns the existing id unchanged when already
//!   loaded.
//! - `LoadExtension` refuses a missing path, missing manifest, unparsable JSON
//!   or missing `publisher`/`name` (mechanism: `Result` with context).
//! - `UpdateState(<ExtensionID>, <State>) -> Result<()>`: refuses an unknown id
//!   (mechanism: `Result`); increments `total_activated` or `total_deactivated`
//!   for the matching state.
//! - `DiscoverExtensions() -> Result<Vec<PathBuf>>`: expands `~` in configured
//!   paths and returns directories holding `package.json` or `manifest.json`,
//!   sorted by path within each configured root; per-path failures are logged
//!   and skipped.
//! - `MUST` keep `ParseManifest` async so reads use the caller's tokio reactor.
//!
//! ## Limits
//!
//! - `UnloadExtension` refuses an unknown id and decrements
//!   `stats.total_loaded` for the removed entry.
//! - `DiscoverInPath` returns an empty list for a missing directory.
//! - `ExtensionStats::total_activation_time_ms` is incremented by
//!   `RecordActivationTime`, called from `ActivationEngine`.
//! - `DetermineExtensionType` classifies WASM by `extension.wasm`, Native by
//!   `Cargo.toml` and JavaScript by an existing `.js`/`.ts` `main`; anything
//!   else is `Unknown`.

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use bbtree::BBTreeMap;

use anyhow::{Context, Result};

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use crate::{Host::Config::HostConfig, WASM::Runtime::WASMRuntime, dev_log};

/// Extension manager for handling extension lifecycle
pub struct ExtensionManagerImpl {

	/// WASM runtime for executing extensions
	wasm_runtime:Arc<WASMRuntime>,

	/// Host configuration
	config:HostConfig,

	/// Loaded extensions
	extensions:Arc<BBTreeMap<String, ExtensionInfo>>,

	/// Extension statistics
	stats:Arc<RwLock<ExtensionStats>>,
}

/// Extension information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionInfo {

	/// Extension ID (e.g., "publisher.extension-name")
	pub id:String,

	/// Extension display name
	pub display_name:String,

	/// Extension description
	pub description:String,

	/// Extension version
	pub version:String,

	/// Publisher name
	pub publisher:String,

	/// Path to extension directory
	pub path:PathBuf,

	/// Entry point file
	pub entry_point:PathBuf,

	/// Activation events
	pub activation_events:Vec<String>,

	/// Type of extension (wasm, native, etc.)
	pub extension_type:ExtensionType,

	/// Extension state
	pub state:ExtensionState,

	/// Extension capabilities
	pub capabilities:Vec<String>,

	/// Dependencies
	pub dependencies:Vec<String>,

	/// Extension manifest (JSON)
	pub manifest:serde_json::Value,

	/// Load timestamp
	pub loaded_at:u64,

	/// Activation timestamp
	pub activated_at:Option<u64>,
}

/// Extension type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExtensionType {

	/// WebAssembly extension
	WASM,

	/// Native Rust extension
	Native,

	/// JavaScript/TypeScript extension (via Cocoon compatibility)
	JavaScript,

	/// Unknown type
	Unknown,
}

/// Extension state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExtensionState {

	/// Extension is loaded but not activated
	Loaded,

	/// Extension is activated and running
	Activated,

	/// Extension is deactivated
	Deactivated,

	/// Extension encountered an error
	Error,
}

/// Extension statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExtensionStats {

	/// Total number of extensions loaded
	pub total_loaded:usize,

	/// Total number of extensions activated
	pub total_activated:usize,

	/// Total number of extensions deactivated
	pub total_deactivated:usize,

	/// Total activation time in milliseconds
	pub total_activation_time_ms:u64,

	/// Number of errors encountered
	pub errors:u64,
}

impl ExtensionManagerImpl {

	/// Get a reference to the underlying WASM runtime
	pub fn WASMRuntime(&self) -> &Arc<WASMRuntime> { &self.wasm_runtime }

	/// Create a new extension manager
	pub fn new(wasm_runtime:Arc<WASMRuntime>, config:HostConfig) -> Self {
		Self {
			config,

			extensions:Arc::new(BBTreeMap::new()),

			stats:Arc::new(RwLock::new(ExtensionStats::default())),

			wasm_runtime,
		}
	}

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

	/// Unload an extension: refuses an unknown id and decrements
	/// `stats.total_loaded` for the removed entry.
	pub async fn UnloadExtension(&self, extension_id:&str) -> Result<()> {
		dev_log!("extensions", "Unloading extension: {}", extension_id);

		if self.extensions.remove(extension_id).is_none() {
			return Err(anyhow::anyhow!(
				"Extension not loaded: {}",

				extension_id
			));
		}

		let mut Stats = self.stats.write().await;

		Stats.total_loaded = Stats.total_loaded.saturating_sub(1);

		dev_log!("extensions", "Extension unloaded: {}", extension_id);

		Ok(())
	}

	/// Get an extension by ID
	pub async fn GetExtension(
		&self,

		extension_id:&str,
	) -> Option<ExtensionInfo> {
		self.extensions.get_cloned(extension_id)
	}

	/// List all loaded extensions
	pub async fn ListExtensions(&self) -> Vec<String> {
		self.extensions
			.range_cloned::<String, _>(..)
			.map(|(ID, _)| ID)
			.collect()
	}

	/// List extensions in a specific state
	pub async fn ListExtensionsByState(
		&self,

		state:ExtensionState,
	) -> Vec<ExtensionInfo> {
		self.extensions
			.range_cloned::<String, _>(..)
			.map(|(_, ext)| ext)
			.filter(|ext| ext.state == state)
			.collect()
	}

	/// Add one activation's measured time to `stats.total_activation_time_ms`.
	pub async fn RecordActivationTime(&self, millis:u64) {
		let mut Stats = self.stats.write().await;

		Stats.total_activation_time_ms =
			Stats.total_activation_time_ms.saturating_add(millis);
	}

	/// Update the state of a loaded extension: refuses an unknown id and
	/// increments the activation or deactivation counter for the new state.
	pub async fn UpdateState(
		&self,

		extension_id:&str,

		state:ExtensionState,
	) -> Result<()> {
		let mut Activated = false;

		let mut Deactivated = false;

		if self
			.extensions
			.update(extension_id, |_, info| {
				info.state = state;

				if state == ExtensionState::Activated {
					info.activated_at =
						Some(G!(Since(std::time::SystemTime::now())));

					Activated = true;
				} else if state == ExtensionState::Deactivated {
					Deactivated = true;
				}
			})
			.is_none()

		{
			return Err(anyhow::anyhow!(
				"Extension not found: {}",

				extension_id
			));
		}

		if Activated {
			let mut stats = self.stats.write().await;

			stats.total_activated += 1;
		} else if Deactivated {
			let mut stats = self.stats.write().await;

			stats.total_deactivated += 1;
		}

		Ok(())
	}

	/// Get extension manager statistics
	pub async fn stats(&self) -> ExtensionStats {
		self.stats.read().await.clone()
	}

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

	/// Discover extensions in a specific path
	async fn DiscoverInPath(&self, path:&str) -> Result<Vec<PathBuf>> {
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

	/// Parse extension manifest
	///
	/// Async so the read uses the caller's tokio reactor: a nested runtime
	/// would panic on a reactor thread ("Cannot block the current thread from
	/// within a runtime").
	async fn ParseManifest(&self, path:&Path) -> Result<serde_json::Value> {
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

	/// Extract extension ID from manifest
	fn ExtractExtensionID(
		&self,

		manifest:&serde_json::Value,
	) -> Result<String> {
		Ok(format!(
			"{}.{}",

			G!(manifest |> Key("publisher") |> Texted).ok_or_else(|| {
				anyhow::anyhow!("Missing publisher in manifest")
			})?,

			G!(manifest |> Key("name") |> Texted)
				.ok_or_else(|| anyhow::anyhow!("Missing name in manifest"))?
		))
	}

	/// Determine extension type
	fn DetermineExtensionType(
		&self,

		path:&Path,

		manifest:&serde_json::Value,
	) -> Result<ExtensionType> {
		// Check for WASM file
		let wasm_path = path.join("extension.wasm");

		if wasm_path.exists() {
			return Ok(ExtensionType::WASM);
		}

		// Check for Rust project
		let cargo_path = path.join("Cargo.toml");

		if cargo_path.exists() {
			return Ok(ExtensionType::Native);
		}

		// Check for JavaScript/TypeScript
		let main = G!(manifest |> Key("main") |> Texted);

		match main {
			Some(main) => {
				if path.join(main).exists()

					&& (main.ends_with(".js") || main.ends_with(".ts"))

				{
					return Ok(ExtensionType::JavaScript);
				}
			},

			None => {},
		}

		Ok(ExtensionType::Unknown)
	}

	/// Extract activation events from manifest
	fn ExtractActivationEvents(
		&self,

		manifest:&serde_json::Value,
	) -> Vec<String> {
		G!(manifest
			|> Key("activationEvents")
			|> Listed
			|> Map(|arr| {
				arr.iter()
					.filter_map(|v| v.as_str().map(|s| s.to_string()))
					.collect()
			})
			|> Default)
	}

	/// Extract capabilities from manifest
	fn ExtractCapabilities(&self, manifest:&serde_json::Value) -> Vec<String> {
		G!(manifest
			|> Key("capabilities")
			|> Objected
			|> Map(|obj| obj.keys().cloned().collect())
			|> Default)
	}

	/// Extract dependencies from manifest
	fn ExtractDependencies(&self, manifest:&serde_json::Value) -> Vec<String> {
		G!(manifest
			|> Key("extensionDependencies")
			|> Listed
			|> Map(|arr| {
				arr.iter()
					.filter_map(|v| v.as_str().map(|s| s.to_string()))
					.collect()
			})
			|> Default)
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn test_extension_type() {
		assert_eq!(ExtensionType::WASM, ExtensionType::WASM);

		assert_eq!(ExtensionType::Native, ExtensionType::Native);

		assert_eq!(ExtensionType::JavaScript, ExtensionType::JavaScript);
	}

	#[test]
	fn test_extension_state() {
		assert_eq!(ExtensionState::Loaded, ExtensionState::Loaded);

		assert_eq!(ExtensionState::Activated, ExtensionState::Activated);

		assert_eq!(ExtensionState::Deactivated, ExtensionState::Deactivated);

		assert_eq!(ExtensionState::Error, ExtensionState::Error);
	}

	#[tokio::test]
	async fn test_extension_manager_creation() {
		assert_eq!(
			ExtensionManagerImpl::new(
				Arc::new(
					crate::WASM::Runtime::WASMRuntime::new(
						crate::WASM::Runtime::WASMConfig::default(),
					)
					.await
					.unwrap(),
				),

				HostConfig::default()
			)
			.ListExtensions()
			.await
			.len(),

			0
		);
	}

	#[test]
	fn test_extension_stats_default() {
		let stats = ExtensionStats::default();

		assert_eq!(stats.total_loaded, 0);

		assert_eq!(stats.total_activated, 0);
	}
}
