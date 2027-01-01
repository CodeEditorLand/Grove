//! # WASM::Engine::ModuleLoader::Methods::Metadata::GetLoadedModules: Get all loaded modules
//!
//! ## Contract
//!
//! - Get all loaded modules.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineModuleLoader {

	/// Get all loaded modules
	pub async fn GetLoadedModules(&self) -> Vec<WASMModule> {
		self.loaded_modules.read().await.clone()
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
