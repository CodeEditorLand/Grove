//! # WASM::Engine::ModuleLoader::Contract::Module::CompiledModule: A compiled module together with the metadata describing it
//!
//! ## Contract
//!
//! - A compiled module together with the metadata describing it.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Engine::ModuleLoader::Contract::Module::WASMModule::Struct as WASMModule;
use crate::WASM::Engine::ModuleLoader::Contract::Options::ModuleLoadOptions::Struct as ModuleLoadOptions;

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

/// A compiled module together with the metadata describing it
///
/// Compilation is the expensive half of loading, so the compiled [`Module`]
/// travels back to the caller instead of being dropped on the floor: a caller
/// that instantiates must not pay for a second compile of the same bytes.
pub struct Struct {
	/// Metadata extracted from the compiled module
	pub metadata:WASMModule,

	/// The compiled module, ready to instantiate
	pub module:Module,

	/// The runtime whose engine compiled `module`; instantiate with a store
	/// from this runtime (or `InstantiateCompiled`).
	pub runtime:Arc<WASMRuntime>,

	/// The load options the module was compiled with.
	pub options:ModuleLoadOptions,
}
