//! # Host::Extension::ExtensionManager::Methods::Accessors::ListExtensionsByState: List extensions in a specific state
//!
//! ## Contract
//!
//! - List extensions in a specific state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionManager {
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
				ExtensionInfo::ContractExtensionInfoRowType as ExtensionInfo,
				ExtensionState::ContractExtensionState as ExtensionState,
			},
			ExtensionExtensionManager,
		},
	},
	WASM::Engine::Runtime::EngineRuntime as WASMRuntime,
	dev_log,
};
