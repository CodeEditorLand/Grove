//! # WASM::Engine::ModuleLoader::Methods::Runtime::RuntimeForOptions: Select or build the runtime whose engine matches `options`
//!
//! ## Contract
//!
//! - Select or build the runtime whose engine matches `options`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Select or build the runtime whose engine matches `options`.
	///
	/// Options equal to `ModuleLoadOptions::default()` reuse the loader's
	/// runtime, keeping a caller's `loader.runtime().CreateStore()` valid.
	pub(in crate::WASM::Engine::ModuleLoader) async fn RuntimeForOptions(
		&self,

		options:&ModuleLoadOptions,
	) -> Result<Arc<WASMRuntime>> {
		if options == &ModuleLoadOptions::default() {
			return Ok(Arc::clone(&self.runtime));
		}

		let base = self.runtime.config();

		let mut effective = base.clone();

		effective.optimized = options.optimized;

		effective.enable_cache = match options.enable_cache {
			true => base.enable_cache || options.cache_dir.is_some(),

			false => false,
		};

		effective.cache_dir =
			options.cache_dir.clone().or_else(|| base.cache_dir.clone());

		if effective == *base {
			return Ok(Arc::clone(&self.runtime));
		}

		let key = OptionsKey(options);

		if let Ok(Runtimes) = self.option_runtimes.lock() {
			if let Some(existing) = Runtimes.get(&key) {
				return Ok(Arc::clone(existing));
			}
		}

		let runtime = Arc::new(
			WASMRuntime::NewWithLimits(
				effective,
				self.runtime.limits().clone(),
			)
			.await?,
		);

		if let Ok(mut Runtimes) = self.option_runtimes.lock() {
			// Bound retained option runtimes so a sequence of distinct
			// engine-option loads cannot grow the map without limit; beyond
			// the cap the new runtime still serves this compiled module.
			if Runtimes.len() < MaxOptionRuntimes {
				let _ = Runtimes.insert(key, Arc::clone(&runtime));
			}
		}

		Ok(runtime)
	}
}

use crate::WASM::Engine::ModuleLoader::Struct;

use crate::WASM::Engine::ModuleLoader::Contract::Options::MaxOptionRuntimes::Const as MaxOptionRuntimes;
use crate::WASM::Engine::ModuleLoader::Contract::Options::ModuleLoadOptions::Struct as ModuleLoadOptions;
use crate::WASM::Engine::ModuleLoader::Support::OptionsKey::Fn as OptionsKey;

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
