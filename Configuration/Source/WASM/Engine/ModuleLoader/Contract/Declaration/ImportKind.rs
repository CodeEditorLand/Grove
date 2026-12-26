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
pub enum Enum {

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
