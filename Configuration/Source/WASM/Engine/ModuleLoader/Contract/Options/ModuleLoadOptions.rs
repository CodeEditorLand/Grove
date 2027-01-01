//! # WASM::Engine::ModuleLoader::Contract::Options::ModuleLoadOptions: module load options
//!
//! ## Contract
//!
//! - `OptionsModuleLoadOptions`: `lazy_compilation`, `enable_cache`,
//!   `cache_dir`, `custom_linker`, `validate` and `optimized` flags.
//! - `Default` enables validation and caching, requests optimized compilation
//!   and leaves the cache directory unset.
//!
//! ## Limits
//!
//! - `lazy_compilation` is advisory: wasmtime 52 compiles eagerly.

pub mod Default;

/// Module loading options
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OptionsModuleLoadOptions {
	/// Enable lazy compilation (advisory: wasmtime 52 compiles eagerly)
	pub lazy_compilation: bool,

	/// Enable the loader-local compiled-module cache
	pub enable_cache: bool,

	/// Cache directory path for wasmtime's compilation cache
	pub cache_dir: Option<PathBuf>,

	/// Require a caller-supplied linker at instantiation
	pub custom_linker: bool,

	/// Validate module before loading
	pub validate: bool,

	/// Optimized compilation (selects the runtime's Cranelift opt level)
	pub optimized: bool,
}

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
