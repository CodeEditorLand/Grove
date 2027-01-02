//! # WASM::Engine::ModuleLoader::Methods::Instantiation::InstantiateCompiledWithExports: instantiate a compiled module with host exports against the runtime that compiled it
//!
//! ## Contract
//!
//! - instantiate a compiled module with host exports against the runtime that
//!   compiled it.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineModuleLoader {
	/// Instantiate a compiled module with host exports against the runtime that
	/// compiled it.
	///
	/// # Errors
	///
	/// Returns an error when the module was loaded with `custom_linker`, the
	/// runtime cannot create a store or linker, a host function cannot be
	/// exported, or instantiation fails.
	pub async fn InstantiateCompiledWithExports(
		&self,

		compiled: &CompiledModule,

		exports: &FunctionExportImpl,
	) -> Result<WASMInstance> {
		if compiled.options.custom_linker {
			return Err(anyhow::anyhow!(
				"Module was loaded with custom_linker enabled; create a store \
				 with CreateStoreFor and instantiate with InstantiateWithLinker"
			));
		}

		let runtime = &compiled.runtime;

		let mut store = runtime.CreateStore()?;

		let mut linker = runtime.CreateLinker(true)?;

		exports.ExportToLinker(&mut linker).await?;

		let instance = linker.instantiate(&mut store, &compiled.module)?;

		Ok(WASMInstance {
			id: GenerateInstanceID(),
			instance,
			module: Arc::new(compiled.module.clone()),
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
					Instance::{
						Exports::InstanceExports as Exports,
						WASMInstance::InstanceWASMInstance as WASMInstance,
					},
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
