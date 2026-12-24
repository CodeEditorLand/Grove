//! # WASM::Engine::ModuleLoader::Methods::Metadata::GetLoadedModules: Get all loaded modules
//!
//! ## Contract
//!
//! - Get all loaded modules.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Get all loaded modules
	pub async fn GetLoadedModules(&self) -> Vec<WASMModule> {
		self.loaded_modules.read().await.clone()
	}
}

use crate::WASM::Engine::ModuleLoader::Struct;

use crate::WASM::Engine::ModuleLoader::Contract::Module::WASMModule::Struct as WASMModule;

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use wasmtime::{Instance, Linker, Module, Store};

use crate::{
	WASM::{
		Bridge::FunctionExport::Struct as FunctionExportImpl,
		Engine::Runtime::{Contract::{StoreData::Struct as StoreData, WASMConfig::Struct as WASMConfig}, Struct as WASMRuntime},
	},
	dev_log,
};
