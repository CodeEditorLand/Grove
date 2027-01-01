//! # WASM::Engine::ModuleLoader::Methods::Loading::LoadFromMemoryWithOptions: Load a WASM module from memory with explicit load options
//!
//! ## Contract
//!
//! - Load a WASM module from memory with explicit load options.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineModuleLoader {

	/// Load a WASM module from memory with explicit load options.
	///
	/// # Errors
	///
	/// Returns an error when the blocking task does not complete or validation
	/// or compilation fails.
	pub async fn LoadFromMemoryWithOptions(
		&self,

		wasm_bytes:&[u8],

		source_type:ModuleSourceType,

		options:&ModuleLoadOptions,
	) -> Result<CompiledModule> {
		self.Load_With_Options(wasm_bytes, source_type, None, options).await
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
