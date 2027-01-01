//! # WASM::Engine::ModuleLoader::Methods::Loading::LoadFromFile: Load a WASM module from a file
//!
//! ## Contract
//!
//! - Load a WASM module from a file.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineModuleLoader {

	/// Load a WASM module from a file
	///
	/// The read, the validation and the cranelift compile all run on a
	/// blocking thread. Compilation is CPU-bound and long enough to stall
	/// every task sharing the calling thread, so it does not belong on the
	/// reactor; the compiled module is handed back so the caller does not
	/// compile the same bytes a second time.
	///
	/// # Errors
	///
	/// Returns an error when the file cannot be read, the blocking task does
	/// not complete, or validation or compilation fails.
	pub async fn LoadFromFile(&self, path:&Path) -> Result<CompiledModule> {
		self.LoadFromFileWithOptions(path, &ModuleLoadOptions::default()).await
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
					Module::CompiledModule::ModuleCompiledModule as CompiledModule,
					Options::ModuleLoadOptions::OptionsModuleLoadOptions as ModuleLoadOptions,
				},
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
