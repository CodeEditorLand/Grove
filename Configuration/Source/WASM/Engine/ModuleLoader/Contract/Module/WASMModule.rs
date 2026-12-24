//! # WASM::Engine::ModuleLoader::Contract::Module::WASMModule: WASM module wrapper with metadata
//!
//! ## Contract
//!
//! - WASM module wrapper with metadata.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Engine::ModuleLoader::Contract::Module::ModuleSourceType::Enum as ModuleSourceType;
use crate::WASM::Engine::ModuleLoader::Contract::Declaration::ImportDeclaration::Struct as ImportDeclaration;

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

/// WASM module wrapper with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Unique module identifier
	pub id:String,

	/// Module name (if available from name section)
	pub name:Option<String>,

	/// Path to the module file (if loaded from disk)
	pub path:Option<PathBuf>,

	/// Module source type
	pub source_type:ModuleSourceType,

	/// Module size in bytes
	pub size:usize,

	/// Exported functions
	pub exported_functions:Vec<String>,

	/// Exported memories
	pub exported_memories:Vec<String>,

	/// Exported tables
	pub exported_tables:Vec<String>,

	/// Import declarations
	pub imports:Vec<ImportDeclaration>,

	/// Compilation timestamp
	pub compiled_at:u64,

	/// Module hash (for caching)
	pub hash:Option<String>,
}
