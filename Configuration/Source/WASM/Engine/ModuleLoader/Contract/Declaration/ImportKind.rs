//! # WASM::Engine::ModuleLoader::Contract::Declaration::ImportKind: Kind of import
//!
//! ## Contract
//!
//! - Kind of import.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Kind of import
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DeclarationImportKind {

	/// Function import
	Function,

	/// Table import
	Table,

	/// Memory import
	Memory,

	/// Global import
	Global,

	/// Tag import
	Tag,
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
