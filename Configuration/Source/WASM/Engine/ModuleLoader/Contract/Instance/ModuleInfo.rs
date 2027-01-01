//! # WASM::Engine::ModuleLoader::Contract::Instance::ModuleInfo: Name, exports and imports extracted from a compiled module
//!
//! ## Contract
//!
//! - Name, exports and imports extracted from a compiled module.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Name, exports and imports extracted from a compiled module.
pub(in crate::WASM::Engine::ModuleLoader) struct InstanceModuleInfo {

	/// Module name from the name section (`wasmtime::Module::name()`), `None`
	/// when the module carries no name section.
	pub(in crate::WASM::Engine::ModuleLoader) name:Option<String>,

	/// Export names grouped by kind.
	pub(in crate::WASM::Engine::ModuleLoader) exports:Exports,

	/// Import declarations.
	pub(in crate::WASM::Engine::ModuleLoader) imports:Vec<ImportDeclaration>,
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
				Instance::Exports::InstanceExports as Exports,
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
