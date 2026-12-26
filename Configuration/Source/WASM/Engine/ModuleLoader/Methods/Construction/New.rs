//! # WASM::Engine::ModuleLoader::Methods::Construction::New: Create a new module loader
//!
//! ## Contract
//!
//! - Create a new module loader.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Create a new module loader
	pub fn new(runtime:Arc<WASMRuntime>, config:WASMConfig) -> Self {
		Self {
			config,

			linkers:Arc::new(RwLock::new(Vec::new())),

			loaded_modules:Arc::new(RwLock::new(Vec::new())),

			module_cache:Arc::new(std::sync::Mutex::new(HashMap::new())),

			option_runtimes:Arc::new(std::sync::Mutex::new(HashMap::new())),

			runtime,
		}
	}
}

use std::{
	collections::HashMap,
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
		Engine::{
			ModuleLoader::Struct,
			Runtime::{
				Contract::{
					StoreData::Struct as StoreData,
					WASMConfig::Struct as WASMConfig,
				},
				Struct as WASMRuntime,
			},
		},
	},
	dev_log,
};
