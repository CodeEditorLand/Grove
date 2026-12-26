//! # WASM::Engine::ModuleLoader::Contract::Declaration::ImportDeclaration: Import declaration for a WASM module
//!
//! ## Contract
//!
//! - Import declaration for a WASM module.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Import declaration for a WASM module
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {

	/// Module name being imported from
	pub module:String,

	/// Name of the imported item
	pub name:String,

	/// Kind of import
	pub kind:ImportKind,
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
		Engine::{
			ModuleLoader::Contract::Declaration::ImportKind::Enum as ImportKind,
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
