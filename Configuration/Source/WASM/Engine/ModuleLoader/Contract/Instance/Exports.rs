//! # WASM::Engine::ModuleLoader::Contract::Instance::Exports: Export names grouped by kind
//!
//! ## Contract
//!
//! - Export names grouped by kind.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Export names grouped by kind.
pub(in crate::WASM::Engine::ModuleLoader) struct Struct {

	/// Exported function names.
	pub(in crate::WASM::Engine::ModuleLoader) functions:Vec<String>,

	/// Exported memory names.
	pub(in crate::WASM::Engine::ModuleLoader) memories:Vec<String>,

	/// Exported table names.
	pub(in crate::WASM::Engine::ModuleLoader) tables:Vec<String>,

	/// Exported global names.
	pub(in crate::WASM::Engine::ModuleLoader) Globals:Vec<String>,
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
