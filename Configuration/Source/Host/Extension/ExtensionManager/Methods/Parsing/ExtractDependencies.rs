//! # Host::Extension::ExtensionManager::Methods::Parsing::ExtractDependencies: Extract dependencies from manifest
//!
//! ## Contract
//!
//! - Extract dependencies from manifest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionManager {
	/// Extract dependencies from manifest
	pub(in crate::Host::Extension::ExtensionManager) fn ExtractDependencies(
		&self,

		manifest: &serde_json::Value,
	) -> Vec<String> {
		Hosted::ExtensionCompatibility::Dependency::Declared_Dependencies_Of::Fn(
			manifest,
		)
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
