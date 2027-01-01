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
pub(in crate::WASM::Engine::ModuleLoader) struct InstanceExports {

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
