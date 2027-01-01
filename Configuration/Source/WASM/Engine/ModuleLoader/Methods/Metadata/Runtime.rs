//! # WASM::Engine::ModuleLoader::Methods::Metadata::Runtime: Get a reference to the underlying WASM runtime
//!
//! ## Contract
//!
//! - Get a reference to the underlying WASM runtime.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineModuleLoader {

	/// Get a reference to the underlying WASM runtime
	pub fn runtime(&self) -> &Arc<WASMRuntime> { &self.runtime }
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
