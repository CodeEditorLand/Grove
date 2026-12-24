//! # WASM::Engine::ModuleLoader::Methods::Instantiation::CreateStoreFor: Create a store from the runtime that compiled `compiled`
//!
//! ## Contract
//!
//! - Create a store from the runtime that compiled `compiled`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Engine::ModuleLoader::Struct;

use crate::WASM::Engine::ModuleLoader::Contract::Module::CompiledModule::Struct as CompiledModule;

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

impl Struct {
	/// Create a store from the runtime that compiled `compiled`.
	///
	/// # Errors
	///
	/// Returns an error when the runtime cannot create a store.
	pub fn CreateStoreFor(
		&self,

		compiled:&CompiledModule,
	) -> Result<Store<StoreData>> {
		compiled.runtime.CreateStore()
	}
}
