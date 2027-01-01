//! # Host::Extension::ExtensionManager::Methods::Parsing::ExtractCapabilities: Extract capabilities from manifest
//!
//! ## Contract
//!
//! - Extract capabilities from manifest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionManager {

	/// Extract capabilities from manifest
	pub(in crate::Host::Extension::ExtensionManager) fn ExtractCapabilities(
		&self,

		manifest:&serde_json::Value,
	) -> Vec<String> {
		G!(manifest
			|> Key("capabilities")
			|> Objected
			|> Map(|obj| obj.keys().cloned().collect())
			|> Default)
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
