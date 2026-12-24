//! # WASM::Engine::ModuleLoader::Methods::Loading::LoadFromFile: Load a WASM module from a file
//!
//! ## Contract
//!
//! - Load a WASM module from a file.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Engine::ModuleLoader::Struct;

use crate::WASM::Engine::ModuleLoader::Contract::Module::CompiledModule::Struct as CompiledModule;
use crate::WASM::Engine::ModuleLoader::Contract::Options::ModuleLoadOptions::Struct as ModuleLoadOptions;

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
