//! # WASM::Engine::ModuleLoader::Methods::Loading::LoadFromFileWithOptions: Load a WASM module from a file with explicit load options
//!
//! ## Contract
//!
//! - Load a WASM module from a file with explicit load options.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineModuleLoader {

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
					Module::{
						CompiledModule::ModuleCompiledModule as CompiledModule,
						ModuleSourceType::ModuleModuleSourceType as ModuleSourceType,
					},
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
