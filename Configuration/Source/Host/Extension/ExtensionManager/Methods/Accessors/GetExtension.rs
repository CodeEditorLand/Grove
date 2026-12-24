//! # Host::Extension::ExtensionManager::Methods::Accessors::GetExtension: Get an extension by ID
//!
//! ## Contract
//!
//! - Get an extension by ID.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Host::Extension::ExtensionManager::Struct;

use crate::Host::Extension::ExtensionManager::Contract::ExtensionInfo::Struct as ExtensionInfo;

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
	/// Get an extension by ID
	pub async fn GetExtension(
		&self,

		extension_id:&str,
	) -> Option<ExtensionInfo> {
		self.extensions.get_cloned(extension_id)
	}
}
