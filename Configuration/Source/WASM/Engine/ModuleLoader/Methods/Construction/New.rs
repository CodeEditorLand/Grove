//! # WASM::Engine::ModuleLoader::Methods::Construction::New: Create a new module loader
//!
//! ## Contract
//!
//! - Create a new module loader.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineModuleLoader {
	/// Create a new module loader
	pub fn new(runtime: Arc<WASMRuntime>, config: WASMConfig) -> Self {
		Self {
			config,

			linkers: Arc::new(RwLock::new(Vec::new())),

			loaded_modules: Arc::new(RwLock::new(Vec::new())),

			module_cache: Arc::new(BBTreeMap::new()),

			option_runtimes: Arc::new(BBTreeMap::new()),

			runtime,
		}
	}
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use anyhow::{Context, Result};
use bbtree::BBTreeMap;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use wasmtime::{Instance, Linker, Module, Store};

use crate::{
	WASM::{
		Bridge::FunctionExport::BridgeFunctionExport as FunctionExportImpl,
		Engine::{
			ModuleLoader::EngineModuleLoader,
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
