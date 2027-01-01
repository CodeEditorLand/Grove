//! # WASM::Engine::ModuleLoader::Contract::Module::CompiledModule: A compiled module together with the metadata describing it
//!
//! ## Contract
//!
//! - A compiled module together with the metadata describing it.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// A compiled module together with the metadata describing it
///
/// Compilation is the expensive half of loading, so the compiled [`Module`]
/// travels back to the caller instead of being dropped on the floor: a caller
/// that instantiates must not pay for a second compile of the same bytes.
pub struct ModuleCompiledModule {
	/// Metadata extracted from the compiled module
	pub metadata: WASMModule,

	/// The compiled module, ready to instantiate
	pub module: Module,

	/// The runtime whose engine compiled `module`; instantiate with a store
	/// from this runtime (or `InstantiateCompiled`).
	pub runtime: Arc<WASMRuntime>,

	/// The load options the module was compiled with.
	pub options: ModuleLoadOptions,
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
				Module::WASMModule::ModuleWASMModule as WASMModule,
				Options::ModuleLoadOptions::OptionsModuleLoadOptions as ModuleLoadOptions,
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
