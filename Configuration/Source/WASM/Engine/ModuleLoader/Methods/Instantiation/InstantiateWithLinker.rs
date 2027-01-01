//! # WASM::Engine::ModuleLoader::Methods::Instantiation::InstantiateWithLinker: Instantiate a module with a caller-supplied linker
//!
//! ## Contract
//!
//! - Instantiate a module with a caller-supplied linker.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineModuleLoader {
	/// Instantiate a module with a caller-supplied linker.
	///
	/// # Errors
	///
	/// Returns an error when the module cannot be instantiated with `linker`.
	pub fn InstantiateWithLinker(
		&self,

		module: &Module,

		mut store: Store<StoreData>,

		linker: Linker<StoreData>,
	) -> Result<WASMInstance> {
		dev_log!("wasm", "Instantiating WASM module with supplied linker");

		let instance = linker.instantiate(&mut store, module)?;

		Ok(WASMInstance {
			id: GenerateInstanceID(),
			instance,
			module: Arc::new(module.clone()),
			store,
		})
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
				Contract::Instance::WASMInstance::InstanceWASMInstance as WASMInstance,
				EngineModuleLoader,
				Support::GenerateInstanceID::Fn as GenerateInstanceID,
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
