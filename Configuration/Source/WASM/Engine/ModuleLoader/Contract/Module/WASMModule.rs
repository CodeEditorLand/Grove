//! # WASM::Engine::ModuleLoader::Contract::Module::WASMModule: WASM module wrapper with metadata
//!
//! ## Contract
//!
//! - WASM module wrapper with metadata.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// WASM module wrapper with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleWASMModule {
	/// Unique module identifier
	pub id: String,

	/// Module name (if available from name section)
	pub name: Option<String>,

	/// Path to the module file (if loaded from disk)
	pub path: Option<PathBuf>,

	/// Module source type
	pub source_type: ModuleSourceType,

	/// Module size in bytes
	pub size: usize,

	/// Exported functions
	pub exported_functions: Vec<String>,

	/// Exported memories
	pub exported_memories: Vec<String>,

	/// Exported tables
	pub exported_tables: Vec<String>,

	/// Import declarations
	pub imports: Vec<ImportDeclaration>,

	/// Compilation timestamp
	pub compiled_at: u64,

	/// Module hash (for caching)
	pub hash: Option<String>,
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
			ModuleLoader::Contract::{
				Declaration::ImportDeclaration::DeclarationImportDeclaration as ImportDeclaration,
				Module::ModuleSourceType::ModuleModuleSourceType as ModuleSourceType,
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
