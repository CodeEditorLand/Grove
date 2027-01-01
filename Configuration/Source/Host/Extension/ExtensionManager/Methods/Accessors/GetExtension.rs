//! # Host::Extension::ExtensionManager::Methods::Accessors::GetExtension: Get an extension by ID
//!
//! ## Contract
//!
//! - Get an extension by ID.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionManager {
	/// Get an extension by ID
	pub async fn GetExtension(
		&self,

		extension_id: &str,
	) -> Option<ExtensionInfoRow> {
		self.extensions.get_cloned(extension_id)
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
			Contract::ExtensionInfo::{
				ContractExtensionInfoRowType as ExtensionInfo,
				ExtensionInfoRow,
			},
			ExtensionExtensionManager,
		},
	},
	WASM::Engine::Runtime::EngineRuntime as WASMRuntime,
	dev_log,
};
