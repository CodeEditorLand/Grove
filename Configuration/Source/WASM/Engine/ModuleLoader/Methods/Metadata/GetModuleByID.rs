//! # WASM::Engine::ModuleLoader::Methods::Metadata::GetModuleByID: Get a loaded module by ID
//!
//! ## Contract
//!
//! - Get a loaded module by ID.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

impl Struct {
	/// Get a loaded module by ID
	pub async fn GetModuleByID(&self, id:&str) -> Option<WASMModule> {
		let loaded = self.loaded_modules.read().await;

		loaded.iter().find(|m| m.id == id).cloned()
	}
}
