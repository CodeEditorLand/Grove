//! # WASM::Engine::ModuleLoader::Methods::Instantiation::CreateStoreFor: Create a store from the runtime that compiled `compiled`
//!
//! ## Contract
//!
//! - Create a store from the runtime that compiled `compiled`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineModuleLoader {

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
			ModuleLoader::{
				Contract::Module::CompiledModule::ModuleCompiledModule as CompiledModule,
				EngineModuleLoader,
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
