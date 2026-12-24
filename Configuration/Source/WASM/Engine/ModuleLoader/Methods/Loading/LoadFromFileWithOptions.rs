//! # WASM::Engine::ModuleLoader::Methods::Loading::LoadFromFileWithOptions: Load a WASM module from a file with explicit load options
//!
//! ## Contract
//!
//! - Load a WASM module from a file with explicit load options.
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
	/// Load a WASM module from a file with explicit load options.
	///
	/// The read runs on the async blocking pool and the compile on a blocking
	/// thread. `options` selects the engine/cache runtime exactly as
	/// [`Self::LoadFromMemoryWithOptions`] does.
	///
	/// # Errors
	///
	/// Returns an error when the file cannot be read, the blocking task does
	/// not complete, or validation or compilation fails.
	pub async fn LoadFromFileWithOptions(
		&self,

		path:&Path,

		options:&ModuleLoadOptions,
	) -> Result<CompiledModule> {
		dev_log!("wasm", "Loading WASM module from file: {:?}", path);

		let wasm_bytes = tokio::fs::read(path)
			.await
			.context(format!("Failed to read WASM file: {:?}", path))?;

		self.Load_With_Options(
			&wasm_bytes,
			ModuleSourceType::File,
			Some(path.to_path_buf()),
			options,
		)
		.await
	}
}
