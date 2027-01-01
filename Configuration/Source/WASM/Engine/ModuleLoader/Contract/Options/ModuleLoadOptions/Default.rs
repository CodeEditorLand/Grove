//! # WASM::Engine::ModuleLoader::Contract::Options::ModuleLoadOptions::Default: default options
//!
//! ## Contract
//!
//! - `Default`: validates and caches, requests optimized compilation and leaves
//!   `cache_dir` unset.
//!
//! ## Limits
//!
//! - Same defaults for every loader.

impl Default for OptionsModuleLoadOptions {
	fn default() -> Self {
		Self {
			cache_dir: None,

			custom_linker: false,

			enable_cache: true,

			lazy_compilation: false,

			optimized: true,

			validate: true,
		}
	}
}

use super::OptionsModuleLoadOptions;
