//! # WASM::Engine::ModuleLoader::Methods::Loading::LoadFromMemory: Load a WASM module from memory
//!
//! ## Contract
//!
//! - Load a WASM module from memory.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Engine::ModuleLoader::Struct;

use crate::WASM::Engine::ModuleLoader::Contract::Module::ModuleSourceType::Enum as ModuleSourceType;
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
	/// Load a WASM module from memory
	///
	/// The compile runs on a blocking thread for the same reason it does in
	/// [`Self::LoadFromFile`]: it is CPU-bound work that would otherwise
	/// occupy a reactor worker.
	///
	/// # Errors
	///
	/// Returns an error when the blocking task does not complete or validation
	/// or compilation fails.
	pub async fn LoadFromMemory(
		&self,

		wasm_bytes:&[u8],

		source_type:ModuleSourceType,
	) -> Result<CompiledModule> {
		self.LoadFromMemoryWithOptions(
			wasm_bytes,
			source_type,
			&ModuleLoadOptions::default(),
		)
		.await
	}
}
