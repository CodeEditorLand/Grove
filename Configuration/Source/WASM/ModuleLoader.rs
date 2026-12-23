//! # WASM::ModuleLoader: load, compile and instantiate WASM modules
//!
//! ## Contract
//!
//! - `ModuleLoaderImpl::new(runtime, config) -> Self`: creates an empty loader
//!   over the given runtime.
//! - `LoadFromFile(path)`, `LoadFromFileWithOptions(path, options)`,
//!   `LoadFromMemory(wasm_bytes, source_type)` and `LoadFromURL(url)` return
//!   `Result<CompiledModule>`; file read and compilation run on blocking
//!   threads; `LoadFromFileWithOptions` applies the same engine/cache options
//!   as `LoadFromMemoryWithOptions`; `LoadFromURL` fetches with
//!   `reqwest::get` and refuses a non-success HTTP status (mechanism: `Result`,
//!   `Guard`).
//! - `LoadFromMemoryWithOptions(wasm_bytes, source_type, options)` honours
//!   `validate`, `enable_cache`, `cache_dir`, `optimized` and `custom_linker`:
//!   `enable_cache` keeps compiled modules in a loader-local cache keyed by
//!   content hash and option set; `cache_dir`/`optimized` select a runtime
//!   whose engine installs wasmtime's compilation cache or Cranelift opt
//!   level; `custom_linker` marks the compiled module as requiring a
//!   caller-supplied linker. `lazy_compilation` is advisory because wasmtime
//!   52 compiles eagerly.
//! - `instantiate(module, store) -> Result<WASMInstance>`: creates a linker
//!   with `async_support = true` and instantiates the module, propagating the
//!   instantiation error unchanged.
//! - `InstantiateCompiled(compiled)` / `InstantiateCompiledWithExports(compiled,
//!   exports)` create the store and linker from `compiled.runtime`, so a
//!   module compiled under per-load options instantiates against the engine
//!   that compiled it; both refuse `custom_linker` modules and direct the
//!   caller to `CreateStoreFor` + `InstantiateWithLinker`.
//! - `InstantiateWithLinker(module, store, linker)` instantiates with a
//!   caller-supplied linker; `InstantiateWithExports(module, store, exports)`
//!   creates a runtime linker, exports the host functions from
//!   `FunctionExportImpl` onto it and instantiates.
//! - `GetLoadedModules`, `GetModuleByID`, `UnloadModule`, `runtime` and
//!   `WASMInstance` expose the loaded metadata and the instance.
//!
//! ## Limits
//!
//! - `lazy_compilation` has no effect: wasmtime 52's `Config` has no lazy
//!   compilation switch, so a requested lazy load logs a warning and compiles
//!   eagerly.
//! - The loader-local cache holds `Module` values (not serialized artifacts);
//!   the disk cache is wasmtime's engine-wide cache, enabled only when the
//!   effective config has `enable_cache` and a cache directory. A relative
//!   `cache_dir` is resolved against the process working directory.
//! - `optimized` and the disk cache are engine settings. Options equal to
//!   `ModuleLoadOptions::default()` reuse the loader's runtime (so a caller
//!   that creates its store from `loader.runtime()` keeps the same engine);
//!   other options select or build a runtime whose engine matches them and
//!   retain that runtime in the loader for reuse, up to eight distinct
//!   option runtimes; beyond the cap a new runtime serves the load and its
//!   compiled module but is not cached.
//! - `ExtractModuleInfo` reads the module name through
//!   `wasmtime::Module::name()` (the name section); a module without a name
//!   section yields `None` and `GenerateModuleID(None)`. `ComputeHash` uses
//!   `DefaultHasher`, not a cryptographic hash.
//! - The `linkers` and `config` fields are stored but never read again after
//!   `new`.
//! - `LoadFromURL` performs no validation before fetching.

use std::{
	collections::HashMap,
	path::{Path, PathBuf},
	sync::Arc,
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use wasmtime::{Instance, Linker, Module, Store};

use crate::{
	WASM::{
		FunctionExport::FunctionExportImpl,
		Runtime::{StoreData, WASMConfig, WASMRuntime},
	},
	dev_log,
};

/// Maximum number of distinct per-option runtimes retained by one loader.
const MaxOptionRuntimes:usize = 8;

/// WASM module wrapper with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WASMModule {
	/// Unique module identifier
	pub id:String,

	/// Module name (if available from name section)
	pub name:Option<String>,

	/// Path to the module file (if loaded from disk)
	pub path:Option<PathBuf>,

	/// Module source type
	pub source_type:ModuleSourceType,

	/// Module size in bytes
	pub size:usize,

	/// Exported functions
	pub exported_functions:Vec<String>,

	/// Exported memories
	pub exported_memories:Vec<String>,

	/// Exported tables
	pub exported_tables:Vec<String>,

	/// Import declarations
	pub imports:Vec<ImportDeclaration>,

	/// Compilation timestamp
	pub compiled_at:u64,

	/// Module hash (for caching)
	pub hash:Option<String>,
}

/// Source type of a WASM module
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ModuleSourceType {
	/// Module loaded from a file
	File,

	/// Module loaded from in-memory bytes
	Memory,

	/// Module loaded from a network URL
	URL,

	/// Module generated dynamically
	Generated,
}

/// Import declaration for a WASM module
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportDeclaration {
	/// Module name being imported from
	pub module:String,

	/// Name of the imported item
	pub name:String,

	/// Kind of import
	pub kind:ImportKind,
}

/// Kind of import
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ImportKind {
	/// Function import
	Function,

	/// Table import
	Table,

	/// Memory import
	Memory,

	/// Global import
	Global,

	/// Tag import
	Tag,
}

/// Module loading options
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleLoadOptions {
	/// Enable lazy compilation (advisory: wasmtime 52 compiles eagerly)
	pub lazy_compilation:bool,

	/// Enable the loader-local compiled-module cache
	pub enable_cache:bool,

	/// Cache directory path for wasmtime's compilation cache
	pub cache_dir:Option<PathBuf>,

	/// Require a caller-supplied linker at instantiation
	pub custom_linker:bool,

	/// Validate module before loading
	pub validate:bool,

	/// Optimized compilation (selects the runtime's Cranelift opt level)
	pub optimized:bool,
}

impl Default for ModuleLoadOptions {
	fn default() -> Self {
		Self {
			cache_dir:None,

			custom_linker:false,

			enable_cache:true,

			lazy_compilation:false,

			optimized:true,

			validate:true,
		}
	}
}

/// Module instance with store
pub struct WASMInstance {
	/// The WASM instance
	pub instance:Instance,

	/// The associated store
	pub store:Store<StoreData>,

	/// Instance ID
	pub id:String,

	/// Module reference
	pub module:Arc<Module>,
}

/// A compiled module together with the metadata describing it
///
/// Compilation is the expensive half of loading, so the compiled [`Module`]
/// travels back to the caller instead of being dropped on the floor: a caller
/// that instantiates must not pay for a second compile of the same bytes.
pub struct CompiledModule {
	/// Metadata extracted from the compiled module
	pub metadata:WASMModule,

	/// The compiled module, ready to instantiate
	pub module:Module,

	/// The runtime whose engine compiled `module`; instantiate with a store
	/// from this runtime (or `InstantiateCompiled`).
	pub runtime:Arc<WASMRuntime>,

	/// The load options the module was compiled with.
	pub options:ModuleLoadOptions,
}

/// WASM Module Loader
pub struct ModuleLoaderImpl {
	/// Runtime used to compile modules and create linkers.
	runtime:Arc<WASMRuntime>,

	/// Runtime configuration retained by the loader; not read by the load
	/// paths.
	config:WASMConfig,

	/// Linker slots reserved by the loader; never read or written after `new`.
	linkers:Arc<RwLock<Vec<Linker<()>>>>,

	/// Metadata of modules recorded as loaded.
	loaded_modules:Arc<RwLock<Vec<WASMModule>>>,

	/// Compiled modules keyed by `(options key, content hash)`.
	module_cache:Arc<std::sync::Mutex<HashMap<String, Module>>>,

	/// Extra runtimes built for non-default per-load engine options.
	option_runtimes:Arc<std::sync::Mutex<HashMap<String, Arc<WASMRuntime>>>>,
}

impl ModuleLoaderImpl {
	/// Create a new module loader
	pub fn new(runtime:Arc<WASMRuntime>, config:WASMConfig) -> Self {
		Self {
			config,

			linkers:Arc::new(RwLock::new(Vec::new())),

			loaded_modules:Arc::new(RwLock::new(Vec::new())),

			module_cache:Arc::new(std::sync::Mutex::new(HashMap::new())),

			option_runtimes:Arc::new(std::sync::Mutex::new(HashMap::new())),

			runtime,
		}
	}

	/// Load a WASM module from a file
	///
	/// The read, the validation and the cranelift compile all run on a
	/// blocking thread. Compilation is CPU-bound and long enough to stall
	/// every task sharing the calling thread, so it does not belong on the
	/// reactor; the compiled module is handed back so the caller does not
	/// compile the same bytes a second time.
	///
	/// # Errors
	///
	/// Returns an error when the file cannot be read, the blocking task does
	/// not complete, or validation or compilation fails.
	pub async fn LoadFromFile(&self, path:&Path) -> Result<CompiledModule> {
		self.LoadFromFileWithOptions(path, &ModuleLoadOptions::default())
			.await
	}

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

		let wasm_bytes = tokio::fs::read(path).await.context(format!(
			"Failed to read WASM file: {:?}",
			path
		))?;

		self.Load_With_Options(
			&wasm_bytes,
			ModuleSourceType::File,
			Some(path.to_path_buf()),
			options,
		)
		.await
	}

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
		self.Load_With_Options(wasm_bytes, source_type, None, options)
			.await
	}

	/// Shared load path for memory and file loads with explicit options.
	async fn Load_With_Options(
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
			true => self
				.module_cache
				.lock()
				.ok()
				.and_then(|Cache| Cache.get(&CacheKey).cloned()),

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

		self.FinishLoad(
			wasm_bytes,
			module,
			runtime,
			options,
			source_type,
			path,
		)
		.await
	}

	/// Load a WASM module from a URL
	///
	/// # Errors
	///
	/// Returns an error when the HTTP fetch fails, the response status is not
	/// successful, or loading the fetched bytes fails.
	pub async fn LoadFromURL(&self, url:&str) -> Result<CompiledModule> {
		dev_log!("wasm", "Loading WASM module from URL: {}", url);

		// Fetch the module
		let response = reqwest::get(url)
			.await
			.context(format!("Failed to fetch WASM module from: {}", url))?;

		G!(Guard(
			response.status().is_success(),
			anyhow::anyhow!(
				"Failed to fetch WASM module: HTTP {}",
				response.status()
			)
		));

		let wasm_bytes = response.bytes().await?;

		self.LoadFromMemory(&wasm_bytes, ModuleSourceType::URL).await
	}

	/// Instantiate a loaded module
	///
	/// Synchronous on purpose: every call in the body is synchronous, and a
	/// caller running on a blocking thread cannot drive a future without
	/// nesting an executor inside the runtime. The linker stays owned by the
	/// runtime, so WASI imports and shadowing are decided in one place.
	///
	/// # Errors
	///
	/// Returns an error when the runtime cannot create the linker or the
	/// module cannot be instantiated.
	pub fn instantiate(
		&self,

		module:&Module,

		mut store:Store<StoreData>,
	) -> Result<WASMInstance> {
		dev_log!("wasm", "Instantiating WASM module");

		// The linker is typed on the store data so the WASI imports it may
		// carry resolve against this store's context.
		let linker = self.runtime.CreateLinker(true)?;

		// Instantiate. The error is propagated untouched: a guest trap travels
		// inside it as a `wasmtime::Trap`, and formatting it here would
		// destroy the type the activation path classifies on.
		let instance = linker.instantiate(&mut store, module)?;

		let instance_id = GenerateInstanceID();

		dev_log!("wasm", "WASM module instantiated: {}", instance_id);

		Ok(WASMInstance {
			id:instance_id,
			instance,
			module:Arc::new(module.clone()),
			store,
		})
	}

	/// Create a store from the runtime that compiled `compiled`.
	///
	/// # Errors
	///
	/// Returns an error when the runtime cannot create a store.
	pub fn CreateStoreFor(
		&self,

		compiled:&CompiledModule,
	) -> Result<Store<StoreData>> {
		compiled.runtime.CreateStore()
	}

	/// Instantiate a compiled module against the runtime that compiled it.
	///
	/// # Errors
	///
	/// Returns an error when the module was loaded with `custom_linker`, the
	/// runtime cannot create a store or linker, or instantiation fails.
	pub fn InstantiateCompiled(
		&self,

		compiled:&CompiledModule,
	) -> Result<WASMInstance> {
		if compiled.options.custom_linker {
			return Err(anyhow::anyhow!(
				"Module was loaded with custom_linker enabled; create a store \
				 with CreateStoreFor and instantiate with InstantiateWithLinker"
			));
		}

		let runtime = &compiled.runtime;

		let mut store = runtime.CreateStore()?;

		let linker = runtime.CreateLinker(true)?;

		let instance = linker.instantiate(&mut store, &compiled.module)?;

		let instance_id = GenerateInstanceID();

		Ok(WASMInstance {
			id:instance_id,
			instance,
			module:Arc::new(compiled.module.clone()),
			store,
		})
	}

	/// Instantiate a compiled module with host exports against the runtime that
	/// compiled it.
	///
	/// # Errors
	///
	/// Returns an error when the module was loaded with `custom_linker`, the
	/// runtime cannot create a store or linker, a host function cannot be
	/// exported, or instantiation fails.
	pub async fn InstantiateCompiledWithExports(
		&self,

		compiled:&CompiledModule,

		exports:&FunctionExportImpl,
	) -> Result<WASMInstance> {
		if compiled.options.custom_linker {
			return Err(anyhow::anyhow!(
				"Module was loaded with custom_linker enabled; create a store \
				 with CreateStoreFor and instantiate with InstantiateWithLinker"
			));
		}

		let runtime = &compiled.runtime;

		let mut store = runtime.CreateStore()?;

		let mut linker = runtime.CreateLinker(true)?;

		exports.ExportToLinker(&mut linker).await?;

		let instance = linker.instantiate(&mut store, &compiled.module)?;

		let instance_id = GenerateInstanceID();

		Ok(WASMInstance {
			id:instance_id,
			instance,
			module:Arc::new(compiled.module.clone()),
			store,
		})
	}

	/// Instantiate a module with a caller-supplied linker.
	///
	/// # Errors
	///
	/// Returns an error when the module cannot be instantiated with `linker`.
	pub fn InstantiateWithLinker(
		&self,

		module:&Module,

		mut store:Store<StoreData>,

		linker:Linker<StoreData>,
	) -> Result<WASMInstance> {
		dev_log!("wasm", "Instantiating WASM module with supplied linker");

		let instance = linker.instantiate(&mut store, module)?;

		let instance_id = GenerateInstanceID();

		Ok(WASMInstance {
			id:instance_id,
			instance,
			module:Arc::new(module.clone()),
			store,
		})
	}

	/// Instantiate a module after exporting `exports` onto a runtime linker.
	///
	/// # Errors
	///
	/// Returns an error when the linker cannot be created, a host function
	/// cannot be exported, or the module cannot be instantiated.
	pub async fn InstantiateWithExports(
		&self,

		module:&Module,

		mut store:Store<StoreData>,

		exports:&FunctionExportImpl,
	) -> Result<WASMInstance> {
		dev_log!(
			"wasm",
			"Instantiating WASM module with exported host functions"
		);

		let mut linker = self.runtime.CreateLinker(true)?;

		exports.ExportToLinker(&mut linker).await?;

		let instance = linker.instantiate(&mut store, module)?;

		let instance_id = GenerateInstanceID();

		Ok(WASMInstance {
			id:instance_id,
			instance,
			module:Arc::new(module.clone()),
			store,
		})
	}

	/// Extract the metadata for a compiled module and record it as loaded
	///
	/// Shared by every load entry point so the metadata shape and the
	/// bookkeeping cannot drift between "from file", "from memory" and
	/// "from url".
	async fn FinishLoad(
		&self,

		wasm_bytes:&[u8],

		module:Module,

		runtime:Arc<WASMRuntime>,

		options:ModuleLoadOptions,

		source_type:ModuleSourceType,

		path:Option<PathBuf>,
	) -> Result<CompiledModule> {
		// Extract module information
		let module_info = self.ExtractModuleInfo(&module);

		// Create module wrapper
		let wasm_module = WASMModule {
			compiled_at:std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)?
				.as_secs(),

			exported_functions:module_info.exports.functions,

			exported_memories:module_info.exports.memories,

			exported_tables:module_info.exports.tables,

			hash:self.ComputeHash(wasm_bytes),

			id:GenerateModuleID(&module_info.name),

			imports:module_info.imports,

			name:module_info.name,

			path,

			size:wasm_bytes.len(),

			source_type,
		};

		// Store the module
		let mut loaded = self.loaded_modules.write().await;

		loaded.push(wasm_module.clone());

		dev_log!("wasm", "WASM module loaded successfully: {}", wasm_module.id);

		Ok(CompiledModule { metadata:wasm_module, module, options, runtime })
	}

	/// Get a reference to the underlying WASM runtime
	pub fn runtime(&self) -> &Arc<WASMRuntime> { &self.runtime }

	/// Get all loaded modules
	pub async fn GetLoadedModules(&self) -> Vec<WASMModule> {
		self.loaded_modules.read().await.clone()
	}

	/// Get a loaded module by ID
	pub async fn GetModuleByID(&self, id:&str) -> Option<WASMModule> {
		let loaded = self.loaded_modules.read().await;

		loaded.iter().find(|m| m.id == id).cloned()
	}

	/// Unload a module
	pub async fn UnloadModule(&self, id:&str) -> Result<bool> {
		let mut loaded = self.loaded_modules.write().await;

		let pos = loaded.iter().position(|m| m.id == id);

		match pos {
			Some(pos) => {
				loaded.remove(pos);

				dev_log!("wasm", "WASM module unloaded: {}", id);

				Ok(true)
			},

			None => Ok(false),
		}
	}

	/// Extract module information from a compiled module
	fn ExtractModuleInfo(&self, module:&Module) -> ModuleInfo {
		let mut exports = Exports {
			functions:Vec::new(),

			Globals:Vec::new(),

			memories:Vec::new(),

			tables:Vec::new(),
		};

		let mut imports = Vec::new();

		for export in module.exports() {
			match export.ty() {
				wasmtime::ExternType::Func(_) => {
					exports.functions.push(export.name().to_string())
				},

				wasmtime::ExternType::Memory(_) => {
					exports.memories.push(export.name().to_string())
				},

				wasmtime::ExternType::Table(_) => {
					exports.tables.push(export.name().to_string())
				},

				wasmtime::ExternType::Global(_) => {
					exports.Globals.push(export.name().to_string())
				},

				_ => {},
			}
		}

		for import in module.imports() {
			imports.push(ImportDeclaration {
				kind:match import.ty() {
					wasmtime::ExternType::Func(_) => ImportKind::Function,

					wasmtime::ExternType::Memory(_) => ImportKind::Memory,

					wasmtime::ExternType::Table(_) => ImportKind::Table,

					wasmtime::ExternType::Global(_) => ImportKind::Global,

					_ => ImportKind::Tag,
				},
				module:import.module().to_string(),
				name:import.name().to_string(),
			});
		}

		ModuleInfo {
			exports, // Would need to parse name section

			imports,

			name:module.name().map(str::to_string),
		}
	}

	/// Compute a hash of the WASM bytes for caching
	fn ComputeHash(&self, wasm_bytes:&[u8]) -> Option<String> {
		Some(ComputeHashValue(wasm_bytes))
	}

	/// Select or build the runtime whose engine matches `options`.
	///
	/// Options equal to `ModuleLoadOptions::default()` reuse the loader's
	/// runtime, keeping a caller's `loader.runtime().CreateStore()` valid.
	async fn RuntimeForOptions(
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

// Helper structures and functions

/// Name, exports and imports extracted from a compiled module.
struct ModuleInfo {
	/// Module name from the name section (`wasmtime::Module::name()`), `None`
	/// when the module carries no name section.
	name:Option<String>,

	/// Export names grouped by kind.
	exports:Exports,

	/// Import declarations.
	imports:Vec<ImportDeclaration>,
}

/// Export names grouped by kind.
struct Exports {
	/// Exported function names.
	functions:Vec<String>,

	/// Exported memory names.
	memories:Vec<String>,

	/// Exported table names.
	tables:Vec<String>,

	/// Exported global names.
	Globals:Vec<String>,
}

/// Validate and compile WASM bytes with explicit load options.
fn CompileBytesWithOptions(
	runtime:&WASMRuntime,

	wasm_bytes:&[u8],

	options:&ModuleLoadOptions,
) -> Result<Module> {
	if options.lazy_compilation {
		dev_log!(
			"wasm",
			"warn: lazy_compilation requested but wasmtime 52 compiles \
			 eagerly; compiling eagerly"
		);
	}

	if runtime.config().optimized != options.optimized {
		dev_log!(
			"wasm",
			"warn: module load optimized={} differs from runtime engine \
			 optimized={}; the engine setting wins",
			options.optimized,
			runtime.config().optimized
		);
	}

	// Validate if option is set
	if options.validate && !runtime.ValidateModule(wasm_bytes)? {
		return Err(anyhow::anyhow!("WASM module validation failed"));
	}

	runtime.CompileModule(wasm_bytes)
}

/// Key for the engine-affecting subset of `ModuleLoadOptions`.
fn OptionsKey(options:&ModuleLoadOptions) -> String {
	format!(
		"opt={};cache={};dir={};lazy={};custom={};validate={}",
		options.optimized,
		options.enable_cache,
		options
			.cache_dir
			.as_ref()
			.map(|path| path.display().to_string())
			.unwrap_or_default(),
		options.lazy_compilation,
		options.custom_linker,
		options.validate
	)
}

/// Content hash of WASM bytes used as the loader-cache key.
fn ComputeHashValue(wasm_bytes:&[u8]) -> String {
	use std::{
		collections::hash_map::DefaultHasher,
		hash::{Hash, Hasher},
	};

	let mut hasher = DefaultHasher::new();

	wasm_bytes.hash(&mut hasher);

	format!("{:x}", hasher.finish())
}

/// Build a module id from the module name, or from a UUID when the name is
/// absent.
fn GenerateModuleID(name:&Option<String>) -> String {
	match name {
		Some(n) => format!("module-{}", n.to_lowercase().replace(' ', "-")),

		None => format!("module-{}", uuid::Uuid::new_v4()),
	}
}

/// Build a unique instance id from a UUID.
fn GenerateInstanceID() -> String {
	format!("instance-{}", uuid::Uuid::new_v4())
}

#[cfg(test)]
mod Test {
	use super::*;

	/// Asserts a fresh loader has no loaded modules.
	#[tokio::test]
	async fn test_module_loader_creation() {
		// Just test creation
		assert_eq!(
			ModuleLoaderImpl::new(
				Arc::new(
					WASMRuntime::new(WASMConfig::default()).await.unwrap()
				),
				WASMConfig::default()
			)
			.GetLoadedModules()
			.await
			.len(),
			0
		);
	}

	/// Asserts the default load options enable validation and caching.
	#[test]
	fn test_module_load_options_default() {
		let options = ModuleLoadOptions::default();

		assert_eq!(options.validate, true);

		assert_eq!(options.enable_cache, true);
	}

	/// Asserts loading from memory returns a compiled module that records
	/// metadata and instantiates.
	#[tokio::test]
	async fn test_load_from_memory_returns_compiled_module() {
		let loader = ModuleLoaderImpl::new(
			Arc::new(WASMRuntime::new(WASMConfig::default()).await.unwrap()),
			WASMConfig::default(),
		);

		// The smallest module that validates: the header and no sections.
		let empty_wasm = b"\0asm\x01\0\0\0";

		let compiled = loader
			.LoadFromMemory(empty_wasm, ModuleSourceType::Memory)
			.await
			.expect("an empty module compiles");

		assert_eq!(compiled.metadata.size, empty_wasm.len());

		assert_eq!(compiled.metadata.source_type, ModuleSourceType::Memory);

		assert_eq!(loader.GetLoadedModules().await.len(), 1);

		// The module that came back is the compiled one, not a placeholder:
		// it instantiates without the bytes being compiled again.
		let store = loader.runtime().CreateStore().unwrap();

		assert!(
			loader
				.instantiate(&compiled.module, store)
				.expect("an empty module instantiates")
				.id
				.starts_with("instance-")
		);
	}

	/// Asserts module ids derive from the name or a fresh UUID and differ.
	#[test]
	fn test_generate_module_id() {
		let id1 = GenerateModuleID(&Some("Test Module".to_string()));

		let id2 = GenerateModuleID(&None);

		assert!(id1.starts_with("module-"));

		assert!(id2.starts_with("module-"));

		assert_ne!(id1, id2);
	}

	/// Asserts a missing file is refused even with explicit load options.
	#[tokio::test]
	async fn test_load_from_file_with_options_rejects_missing_path() {
		let loader = ModuleLoaderImpl::new(
			Arc::new(WASMRuntime::new(WASMConfig::default()).await.unwrap()),
			WASMConfig::default(),
		);

		let result = loader
			.LoadFromFileWithOptions(
				std::path::Path::new("land-test-missing-module.wasm"),
				&ModuleLoadOptions::default(),
			)
			.await;

		assert!(result.is_err(), "a missing WASM file must be refused");
	}
}
