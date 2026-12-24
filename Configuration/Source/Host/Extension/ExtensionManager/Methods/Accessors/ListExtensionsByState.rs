//! # Host::Extension::ExtensionManager::Methods::Accessors::ListExtensionsByState: List extensions in a specific state
//!
//! ## Contract
//!
//! - List extensions in a specific state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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
