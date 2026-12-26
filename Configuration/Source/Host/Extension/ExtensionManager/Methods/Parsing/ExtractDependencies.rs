//! # Host::Extension::ExtensionManager::Methods::Parsing::ExtractDependencies: Extract dependencies from manifest
//!
//! ## Contract
//!
//! - Extract dependencies from manifest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Extract dependencies from manifest
	pub(in crate::Host::Extension::ExtensionManager) fn ExtractDependencies(
		&self,

		manifest:&serde_json::Value,
	) -> Vec<String> {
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

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use bbtree::BBTreeMap;

use anyhow::{Context, Result};

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use crate::{
	Host::{
		Configuration::Config::Struct as HostConfig,
		Extension::ExtensionManager::Struct,
	},
	WASM::Engine::Runtime::Struct as WASMRuntime,
	dev_log,
};
