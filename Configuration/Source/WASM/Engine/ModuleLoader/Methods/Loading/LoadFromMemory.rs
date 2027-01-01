//! # WASM::Engine::ModuleLoader::Methods::Loading::LoadFromMemory: Load a WASM module from memory
//!
//! ## Contract
//!
//! - Load a WASM module from memory.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineModuleLoader {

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
