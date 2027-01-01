//! # WASM::Engine::ModuleLoader::Methods::Instantiation::Instantiate: Instantiate a loaded module
//!
//! ## Contract
//!
//! - Instantiate a loaded module.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineModuleLoader {

	/// Instantiate a loaded module
	///
	/// Synchronous on purpose: every call in the body is synchronous, and a
	/// caller running on a blocking thread cannot drive a future without
	/// nesting an executor inside the runtime. The linker stays owned by the
	/// runtime, so WASI imports and shadowing are decided in one place.
	///
	/// # Errors
	///
	/// Returns an error when the runtime cannot create the linker or the
	/// module cannot be instantiated.
	pub fn instantiate(
		&self,

		module:&Module,

		mut store:Store<StoreData>,
	) -> Result<WASMInstance> {
		dev_log!("wasm", "Instantiating WASM module");

		// The linker is typed on the store data so the WASI imports it may
		// carry resolve against this store's context.
		let linker = self.runtime.CreateLinker(true)?;

		// Instantiate. The error is propagated untouched: a guest trap travels
		// inside it as a `wasmtime::Trap`, and formatting it here would
		// destroy the type the activation path classifies on.
		let instance = linker.instantiate(&mut store, module)?;

		let instance_id = GenerateInstanceID();

		dev_log!("wasm", "WASM module instantiated: {}", instance_id);

		Ok(WASMInstance {
			id:instance_id,
			instance,
			module:Arc::new(module.clone()),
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
