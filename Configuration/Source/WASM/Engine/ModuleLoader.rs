//! # WASM::Engine::ModuleLoader: load, compile and instantiate WASM modules
//!
//! ## Contract
//!
//! - `Struct::new(runtime, config) -> Self`: creates an empty loader over the
//!   given runtime.
//! - `Methods::Loading::LoadFromFile(path)`, `LoadFromFileWithOptions(path,
//!   options)`, `LoadFromMemory(wasm_bytes, source_type)` and
//!   `LoadFromURL(url)` return `Result<CompiledModule>`; file read and
//!   compilation run on blocking threads; `LoadFromFileWithOptions` applies the
//!   same engine/cache options as `LoadFromMemoryWithOptions`; `LoadFromURL`
//!   fetches with `reqwest::get` and refuses a non-success HTTP status
//!   (mechanism: `Result`, `Guard`).
//! - `Methods::Loading::LoadFromMemoryWithOptions(wasm_bytes, source_type,
//!   options)` honours `validate`, `enable_cache`, `cache_dir`, `optimized` and
//!   `custom_linker`: `enable_cache` keeps compiled modules in a loader-local
//!   cache keyed by content hash and option set; `cache_dir`/`optimized` select
//!   a runtime whose engine installs wasmtime's compilation cache or Cranelift
//!   opt level; `custom_linker` marks the compiled module as requiring a
//!   caller-supplied linker. `lazy_compilation` is advisory because wasmtime 52
//!   compiles eagerly.
//! - `Methods::Instantiation::instantiate(module, store) ->
//!   Result<WASMInstance>`: creates a linker with `async_support = true` and
//!   instantiates the module, propagating the instantiation error unchanged.
//! - `Methods::Instantiation::InstantiateCompiled(compiled)` /
//!   `InstantiateCompiledWithExports(compiled, exports)` create the store and
//!   linker from `compiled.runtime`, so a module compiled under per-load
//!   options instantiates against the engine that compiled it; both refuse
//!   `custom_linker` modules and direct the caller to `CreateStoreFor` +
//!   `InstantiateWithLinker`.
//! - `Methods::Instantiation::InstantiateWithLinker(module, store, linker)`
//!   instantiates with a caller-supplied linker;
//!   `InstantiateWithExports(module, store, exports)` creates a runtime linker,
//!   exports the host functions from `FunctionExportImpl` onto it and
//!   instantiates.
//! - `Methods::Metadata::{GetLoadedModules, GetModuleByID, UnloadModule,
//!   runtime}` and `Contract::Instance::WASMInstance` expose the loaded
//!   metadata and the instance.
//!
//! ## Limits
//!
//! - `lazy_compilation` has no effect: wasmtime 52's `Config` has no lazy
//!   compilation switch, so a requested lazy load logs a warning and compiles
//!   eagerly.
//! - The loader-local cache holds `(Module, runtime)` pairs (not serialized
//!   artifacts), so a cache hit returns the runtime whose engine compiled the
//!   module; the disk cache is wasmtime's engine-wide cache, enabled only when
//!   the effective config has `enable_cache` and a cache directory. A relative
//!   `cache_dir` is resolved against the process working directory.
//! - `optimized` and the disk cache are engine settings. Options equal to
//!   `ModuleLoadOptions::default()` reuse the loader's runtime (so a caller
//!   that creates its store from `loader.runtime()` keeps the same engine);
//!   other options select or build a runtime whose engine matches them and
//!   retain that runtime in the loader for reuse, up to eight distinct option
//!   runtimes; beyond the cap a new runtime serves the load. When
//!   `enable_cache` is set, the module cache retains the compiling runtime with
//!   the module so a cache hit always uses the same engine.
//! - `Methods::Runtime::ExtractModuleInfo` reads the module name through
//!   `wasmtime::Module::name()` (the name section); a module without a name
//!   section yields `None` and `GenerateModuleID(None)`.
//!   `Methods::Runtime::ComputeHash` uses `Hosted::Digest::Fnv64`, not a
//!   cryptographic hash.
//! - The `linkers` and `config` fields are stored but never read again after
//!   `new`.
//! - `Methods::Loading::LoadFromURL` performs no validation before fetching.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Contract`: `Declaration`, `Instance`, `Module`, `Options`.
//! - `Methods`: `Construction`, `Instantiation`, `Loading`, `Metadata`,
//!   `Runtime`.
//! - `Support`: `CompileBytesWithOptions`, `ComputeHashValue`,
//!   `GenerateInstanceID`, `GenerateModuleID`, `OptionsKey`.
//! - `Test`: the loader tests.

pub mod Contract;

pub mod Methods;

pub mod Support;

#[cfg(test)]
mod Test;

/// WASM Module Loader
pub struct EngineModuleLoader {

	/// Runtime used to compile modules and create linkers.
	pub(in crate::WASM::Engine::ModuleLoader) runtime:Arc<WASMRuntime>,

	/// Runtime configuration retained by the loader; not read by the load
	/// paths.
	pub(in crate::WASM::Engine::ModuleLoader) config:WASMConfig,

	/// Linker slots reserved by the loader; never read or written after `new`.
	pub(in crate::WASM::Engine::ModuleLoader) linkers:
		Arc<RwLock<Vec<Linker<()>>>>,

	/// Metadata of modules recorded as loaded.
	pub(in crate::WASM::Engine::ModuleLoader) loaded_modules:
		Arc<RwLock<Vec<WASMModule>>>,

	/// Compiled modules keyed by `(options key, content hash)`, paired with
	/// the runtime whose engine compiled them.
	pub(in crate::WASM::Engine::ModuleLoader) module_cache:
		Arc<BBTreeMap<String, (Module, Arc<WASMRuntime>)>>,

	/// Extra runtimes built for non-default per-load engine options.
	pub(in crate::WASM::Engine::ModuleLoader) option_runtimes:
		Arc<BBTreeMap<String, Arc<WASMRuntime>>>,
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use anyhow::{Context, Result};

use bbtree::BBTreeMap;

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use wasmtime::{Instance, Linker, Module, Store};

use crate::{
	WASM::{
		Bridge::FunctionExport::BridgeFunctionExport as FunctionExportImpl,
		Engine::{
			ModuleLoader::Contract::{
				Module::WASMModule::ModuleWASMModule as WASMModule,
				Options::ModuleLoadOptions::OptionsModuleLoadOptions as ModuleLoadOptions,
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
