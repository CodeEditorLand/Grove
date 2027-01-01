//! # WASM::Engine::ModuleLoader::Methods::Loading::Load_With_Options: Shared load path for memory and file loads with explicit options
//!
//! ## Contract
//!
//! - Shared load path for memory and file loads with explicit options.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineModuleLoader {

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

		// The content hash is needed twice: as the metadata fingerprint of the
		// loaded module and, when caching is on, as the cache key. Compute it
		// once here instead of hashing the whole module twice. When caching is
		// off, skip the cache-key formatting entirely.
		let content_hash = ComputeHashValue(wasm_bytes);

		let CacheKey = match options.enable_cache {
			true => Some(format!("{}:{}", OptionsKey(options), content_hash)),

			false => None,
		};

		let Cached = match &CacheKey {
			Some(key) => self.module_cache.get_cloned(key),

			None => None,
		};

		let (module, runtime) = match Cached {
			Some((module, runtime)) => (module, runtime),

			None => {
				let runtime = self.RuntimeForOptions(options).await?;

				let bytes = wasm_bytes.to_vec();

				let compile_runtime = Arc::clone(&runtime);

				let compile_options = options.clone();

				let module = Hosted::Execution::Spawn::Blocking(
					Hosted::Execution::Lane::ExecutionLane::Background,

					move || {
						CompileBytesWithOptions(
							&compile_runtime,

							&bytes,

							&compile_options,
						)
					},
				)
				.await
				.await
				.map_err(|error| {
					anyhow::anyhow!(
						"WASM compile task did not complete: {}",

						error
					)
				})??;

				if let Some(key) = CacheKey {
					let _ = self
						.module_cache
						.insert(key, (module.clone(), Arc::clone(&runtime)));
				}

				(module, runtime)
			},
		};

		self.FinishLoad(
			wasm_bytes,

			content_hash,

			module,

			runtime,

			options.clone(),

			source_type,

			path,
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
				Support::{
					CompileBytesWithOptions::Fn as CompileBytesWithOptions,
					ComputeHashValue::Fn as ComputeHashValue,
					OptionsKey::Fn as OptionsKey,
				},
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
