//! # Host::Extension::ExtensionManager::Methods::Accessors::WASMRuntime: Get a reference to the underlying WASM runtime
//!
//! ## Contract
//!
//! - Get a reference to the underlying WASM runtime.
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
	/// Get a reference to the underlying WASM runtime
	pub fn WASMRuntime(&self) -> &Arc<WASMRuntime> { &self.wasm_runtime }
}
