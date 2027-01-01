//! # WASM::Engine::ModuleLoader::Contract::Module::ModuleSourceType: Source type of a WASM module
//!
//! ## Contract
//!
//! - Source type of a WASM module.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Source type of a WASM module
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ModuleModuleSourceType {

	/// Module loaded from a file
	File,

	/// Module loaded from in-memory bytes
	Memory,

	/// Module loaded from a network URL
	URL,

	/// Module generated dynamically
	Generated,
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
		Engine::Runtime::{
			Contract::{
				StoreData::ContractStoreData as StoreData,
				WASMConfig::WASMConfiguration as WASMConfig,
			},
			EngineRuntime as WASMRuntime,
		},
	},
	dev_log,
};
