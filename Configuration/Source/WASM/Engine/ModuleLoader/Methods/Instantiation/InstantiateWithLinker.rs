//! # WASM::Engine::ModuleLoader::Methods::Instantiation::InstantiateWithLinker: Instantiate a module with a caller-supplied linker
//!
//! ## Contract
//!
//! - Instantiate a module with a caller-supplied linker.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Instantiate a module with a caller-supplied linker.
	///
	/// # Errors
	///
	/// Returns an error when the module cannot be instantiated with `linker`.
	pub fn InstantiateWithLinker(
		&self,

		module:&Module,

		mut store:Store<StoreData>,

		linker:Linker<StoreData>,
	) -> Result<WASMInstance> {
		dev_log!("wasm", "Instantiating WASM module with supplied linker");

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

use crate::WASM::Engine::ModuleLoader::Struct;

use crate::WASM::Engine::ModuleLoader::Contract::Instance::WASMInstance::Struct as WASMInstance;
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
