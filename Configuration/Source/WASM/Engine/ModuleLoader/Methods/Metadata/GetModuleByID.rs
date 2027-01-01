//! # WASM::Engine::ModuleLoader::Methods::Metadata::GetModuleByID: Get a loaded module by ID
//!
//! ## Contract
//!
//! - Get a loaded module by ID.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineModuleLoader {

	/// Get a loaded module by ID
	pub async fn GetModuleByID(&self, id:&str) -> Option<WASMModule> {
		let loaded = self.loaded_modules.read().await;

		loaded.iter().find(|m| m.id == id).cloned()
	}
}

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
		Bridge::FunctionExport::BridgeFunctionExport as FunctionExportImpl,
		Engine::{
			ModuleLoader::{
				Contract::Module::WASMModule::ModuleWASMModule as WASMModule,
				EngineModuleLoader,
			},
			Runtime::{
				Contract::{
					StoreData::ContractStoreData as StoreData,
					WASMConfig::WASMConfiguration as WASMConfig,
				},
				EngineRuntime as WASMRuntime,
			},
		},
	},
	dev_log,
};
