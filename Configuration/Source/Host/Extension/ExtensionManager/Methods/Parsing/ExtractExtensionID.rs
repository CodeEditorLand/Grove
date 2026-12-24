//! # Host::Extension::ExtensionManager::Methods::Parsing::ExtractExtensionID: Extract extension ID from manifest
//!
//! ## Contract
//!
//! - Extract extension ID from manifest.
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
	/// Extract extension ID from manifest
	pub(in crate::Host::Extension::ExtensionManager) fn ExtractExtensionID(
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
}
