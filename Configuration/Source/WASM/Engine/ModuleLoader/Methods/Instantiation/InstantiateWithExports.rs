//! # WASM::Engine::ModuleLoader::Methods::Instantiation::InstantiateWithExports: Instantiate a module after exporting `exports` onto a runtime linker
//!
//! ## Contract
//!
//! - Instantiate a module after exporting `exports` onto a runtime linker.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineModuleLoader {
	/// Instantiate a module after exporting `exports` onto a runtime linker.
	///
	/// # Errors
	///
	/// Returns an error when the linker cannot be created, a host function
	/// cannot be exported, or the module cannot be instantiated.
	pub async fn InstantiateWithExports(
		&self,

		module: &Module,

		mut store: Store<StoreData>,

		exports: &FunctionExportImpl,
	) -> Result<WASMInstance> {
		dev_log!(
			"wasm",
			"Instantiating WASM module with exported host functions"
		);

		let mut linker = self.runtime.CreateLinker(true)?;

		exports.ExportToLinker(&mut linker).await?;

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
				Contract::Instance::{
					Exports::InstanceExports as Exports,
					WASMInstance::InstanceWASMInstance as WASMInstance,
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
