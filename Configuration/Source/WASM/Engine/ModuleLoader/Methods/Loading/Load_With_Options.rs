//! # WASM::Engine::ModuleLoader::Methods::Loading::Load_With_Options: Shared load path for memory and file loads with explicit options
//!
//! ## Contract
//!
//! - Shared load path for memory and file loads with explicit options.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

		let options = options.clone();

		let CacheKey = format!(
			"{}:{}",
			OptionsKey(&options),
			ComputeHashValue(wasm_bytes)
		);

		let Cached = match options.enable_cache {
			true => self.module_cache.get_cloned(&CacheKey),

			false => None,
		};

		let (module, runtime) = match Cached {
			Some((module, runtime)) => (module, runtime),

			None => {
				let runtime = self.RuntimeForOptions(&options).await?;

				let bytes = wasm_bytes.to_vec();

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
					let _ = self.module_cache.insert(
						CacheKey,
						(module.clone(), Arc::clone(&runtime)),
					);
				}

				(module, runtime)
			},
		};

		self.FinishLoad(wasm_bytes, module, runtime, options, source_type, path)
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
		Bridge::FunctionExport::Struct as FunctionExportImpl,
		Engine::{
			ModuleLoader::{
				Contract::{
					Module::{
						CompiledModule::Struct as CompiledModule,
						ModuleSourceType::Enum as ModuleSourceType,
					},
					Options::ModuleLoadOptions::Struct as ModuleLoadOptions,
				},
				Struct,
				Support::{
					CompileBytesWithOptions::Fn as CompileBytesWithOptions,
					ComputeHashValue::Fn as ComputeHashValue,
					OptionsKey::Fn as OptionsKey,
				},
			},
			Runtime::{
				Contract::{
					StoreData::Struct as StoreData,
					WASMConfig::Struct as WASMConfig,
				},
				Struct as WASMRuntime,
			},
		},
	},
	dev_log,
};
