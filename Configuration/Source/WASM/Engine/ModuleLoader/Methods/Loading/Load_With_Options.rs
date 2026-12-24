//! # WASM::Engine::ModuleLoader::Methods::Loading::Load_With_Options: Shared load path for memory and file loads with explicit options
//!
//! ## Contract
//!
//! - Shared load path for memory and file loads with explicit options.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Engine::ModuleLoader::Struct;

use crate::WASM::Engine::ModuleLoader::Contract::Module::ModuleSourceType::Enum as ModuleSourceType;
use crate::WASM::Engine::ModuleLoader::Contract::Module::CompiledModule::Struct as CompiledModule;
use crate::WASM::Engine::ModuleLoader::Contract::Options::ModuleLoadOptions::Struct as ModuleLoadOptions;
use crate::WASM::Engine::ModuleLoader::Support::CompileBytesWithOptions::Fn as CompileBytesWithOptions;
use crate::WASM::Engine::ModuleLoader::Support::OptionsKey::Fn as OptionsKey;
use crate::WASM::Engine::ModuleLoader::Support::ComputeHashValue::Fn as ComputeHashValue;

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
	/// Shared load path for memory and file loads with explicit options.
	pub(in crate::WASM::Engine::ModuleLoader) async fn Load_With_Options(
		&self,

		wasm_bytes:&[u8],

		source_type:ModuleSourceType,

		path:Option<PathBuf>,

		options:&ModuleLoadOptions,
	) -> Result<CompiledModule> {
		dev_log!(
			"wasm",
			"Loading WASM module from memory ({} bytes)",
			wasm_bytes.len()
		);

		let bytes = wasm_bytes.to_vec();

		let options = options.clone();

		let runtime = self.RuntimeForOptions(&options).await?;

		let CacheKey = format!(
			"{}:{}",
			OptionsKey(&options),
			ComputeHashValue(wasm_bytes)
		);

		let Cached = match options.enable_cache {
			true => {
				self.module_cache
					.lock()
					.ok()
					.and_then(|Cache| Cache.get(&CacheKey).cloned())
			},

			false => None,
		};

		let module = match Cached {
			Some(module) => module,

			None => {
				let compile_runtime = Arc::clone(&runtime);

				let compile_options = options.clone();

				let module = tokio::task::spawn_blocking(move || {
					CompileBytesWithOptions(
						&compile_runtime,
						&bytes,
						&compile_options,
					)
				})
				.await
				.map_err(|error| {
					anyhow::anyhow!(
						"WASM compile task did not complete: {}",
						error
					)
				})??;

				if options.enable_cache {
					if let Ok(mut Cache) = self.module_cache.lock() {
						let _ = Cache.insert(CacheKey, module.clone());
					}
				}

				module
			},
		};

		self.FinishLoad(wasm_bytes, module, runtime, options, source_type, path)
			.await
	}
}
