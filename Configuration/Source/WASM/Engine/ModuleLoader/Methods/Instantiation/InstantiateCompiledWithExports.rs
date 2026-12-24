//! # WASM::Engine::ModuleLoader::Methods::Instantiation::InstantiateCompiledWithExports: Instantiate a compiled module with host exports against the runtime that
//!
//! ## Contract
//!
//! - Instantiate a compiled module with host exports against the runtime that.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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

		compiled:&CompiledModule,

		exports:&FunctionExportImpl,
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

		let instance_id = GenerateInstanceID();

		Ok(WASMInstance {
			id:instance_id,
			instance,
			module:Arc::new(compiled.module.clone()),
			store,
		})
	}
}

use crate::WASM::Engine::ModuleLoader::Struct;

use crate::WASM::Engine::ModuleLoader::Contract::Module::CompiledModule::Struct as CompiledModule;
use crate::WASM::Engine::ModuleLoader::Contract::Instance::WASMInstance::Struct as WASMInstance;
use crate::WASM::Engine::ModuleLoader::Contract::Instance::Exports::Struct as Exports;
use crate::WASM::Engine::ModuleLoader::Support::GenerateInstanceID::Fn as GenerateInstanceID;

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
