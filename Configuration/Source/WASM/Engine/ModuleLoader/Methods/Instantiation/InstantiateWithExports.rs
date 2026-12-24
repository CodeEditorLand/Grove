//! # WASM::Engine::ModuleLoader::Methods::Instantiation::InstantiateWithExports: Instantiate a module after exporting `exports` onto a runtime linker
//!
//! ## Contract
//!
//! - Instantiate a module after exporting `exports` onto a runtime linker.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Engine::ModuleLoader::Struct;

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

impl Struct {
	/// Instantiate a module after exporting `exports` onto a runtime linker.
	///
	/// # Errors
	///
	/// Returns an error when the linker cannot be created, a host function
	/// cannot be exported, or the module cannot be instantiated.
	pub async fn InstantiateWithExports(
		&self,

		module:&Module,

		mut store:Store<StoreData>,

		exports:&FunctionExportImpl,
	) -> Result<WASMInstance> {
		dev_log!(
			"wasm",
			"Instantiating WASM module with exported host functions"
		);

		let mut linker = self.runtime.CreateLinker(true)?;

		exports.ExportToLinker(&mut linker).await?;

		let instance = linker.instantiate(&mut store, module)?;

		let instance_id = GenerateInstanceID();

		Ok(WASMInstance {
			id:instance_id,
			instance,
			module:Arc::new(module.clone()),
			store,
		})
	}
}
