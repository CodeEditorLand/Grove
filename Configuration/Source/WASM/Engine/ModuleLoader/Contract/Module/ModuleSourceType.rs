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
pub enum Enum {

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
		Bridge::FunctionExport::Struct as FunctionExportImpl,
		Engine::Runtime::{
			Contract::{
				StoreData::Struct as StoreData,
				WASMConfig::Struct as WASMConfig,
			},
			Struct as WASMRuntime,
		},
	},
	dev_log,
};
