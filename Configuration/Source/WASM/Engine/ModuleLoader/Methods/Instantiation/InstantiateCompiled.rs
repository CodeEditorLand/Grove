//! # WASM::Engine::ModuleLoader::Methods::Instantiation::InstantiateCompiled: Instantiate a compiled module against the runtime that compiled it
//!
//! ## Contract
//!
//! - Instantiate a compiled module against the runtime that compiled it.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineModuleLoader {

	/// Instantiate a compiled module against the runtime that compiled it.
	///
	/// # Errors
	///
	/// Returns an error when the module was loaded with `custom_linker`, the
	/// runtime cannot create a store or linker, or instantiation fails.
	pub fn InstantiateCompiled(
		&self,

		compiled:&CompiledModule,
	) -> Result<WASMInstance> {
		if compiled.options.custom_linker {
			return Err(anyhow::anyhow!(
				"Module was loaded with custom_linker enabled; create a store \
				 with CreateStoreFor and instantiate with InstantiateWithLinker"
			));
		}

		let runtime = &compiled.runtime;

		let mut store = runtime.CreateStore()?;

		let linker = runtime.CreateLinker(true)?;

		let instance = linker.instantiate(&mut store, &compiled.module)?;

		Ok(WASMInstance {
			id:GenerateInstanceID(),
			instance,
			module:Arc::new(compiled.module.clone()),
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
				Contract::{
					Instance::WASMInstance::InstanceWASMInstance as WASMInstance,
					Module::CompiledModule::ModuleCompiledModule as CompiledModule,
				},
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
