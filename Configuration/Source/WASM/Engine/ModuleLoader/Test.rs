//! # WASM::Engine::ModuleLoader::Test: module loader tests
//!
//! ## Contract
//!
//! - Covers loader creation, default options, loading from memory, module id
//!   generation and missing-file refusal.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here compiles a real multi-section module or fetches a URL.

#[cfg(test)]
mod Test {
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

		// The content hash is computed once per load and reused for the
		// metadata fingerprint (and for the cache key when caching is on).
		assert_eq!(compiled.metadata.hash, Some(ComputeHashValue(empty_wasm)));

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
		assert!(
			ModuleLoaderImpl::new(
				Arc::new(
					WASMRuntime::new(WASMConfig::default()).await.unwrap()
				),

				WASMConfig::default(),
			)
			.LoadFromFileWithOptions(
				std::path::Path::new("land-test-missing-module.wasm"),

				&ModuleLoadOptions::default(),
			)
			.await
			.is_err(),

			"a missing WASM file must be refused"
		);
	}

	/// Asserts a cached module is returned with the runtime that compiled it
	/// even after the option-runtime retention cap is reached, so the cached
	/// module never pairs with a fresh engine.
	#[tokio::test]
	async fn test_cached_module_keeps_compiling_runtime_beyond_option_runtime_cap()

	 {
		let loader = ModuleLoaderImpl::new(
			Arc::new(WASMRuntime::new(WASMConfig::default()).await.unwrap()),

			WASMConfig::default(),
		);

		// Fill the retained option-runtime map with the maximum number of
		// distinct non-default engine configurations.
		for Index in 0..8 {
			loader
				.LoadFromMemoryWithOptions(
					b"\0asm\x01\0\0\0",

					ModuleSourceType::Memory,

					&ModuleLoadOptions {
						cache_dir:Some(std::path::PathBuf::from(format!(
							"land-test-cache-{}",

							Index
						))),

						enable_cache:false,

						..ModuleLoadOptions::default()
					},
				)
				.await
				.expect("a module loads under a distinct option set");
		}

		let options = ModuleLoadOptions {
			enable_cache:true,

			optimized:false,

			..ModuleLoadOptions::default()
		};

		let First = loader
			.LoadFromMemoryWithOptions(
				b"\0asm\x01\0\0\0",

				ModuleSourceType::Memory,

				&options,
			)
			.await
			.expect("the first load compiles and caches");

		let Second = loader
			.LoadFromMemoryWithOptions(
				b"\0asm\x01\0\0\0",

				ModuleSourceType::Memory,

				&options,
			)
			.await
			.expect("the second load hits the module cache");

		// The cache hit must carry the runtime that compiled the cached
		// module; pairing it with a fresh engine fails instantiation.
		assert!(Arc::ptr_eq(&First.runtime, &Second.runtime));

		assert!(
			loader
				.InstantiateCompiled(&Second)
				.expect("a cached module instantiates against its runtime")
				.id
				.starts_with("instance-")
		);
	}

	use std::sync::Arc;

	use crate::WASM::Engine::{
		ModuleLoader::{
			Contract::{
				Module::ModuleSourceType::ModuleModuleSourceType as ModuleSourceType,
				Options::ModuleLoadOptions::OptionsModuleLoadOptions as ModuleLoadOptions,
			},
			EngineModuleLoader as ModuleLoaderImpl,
			Support::{
				ComputeHashValue::Fn as ComputeHashValue,
				GenerateModuleID::Fn as GenerateModuleID,
			},
		},
		Runtime::{
			Contract::WASMConfig::WASMConfiguration as WASMConfig,
			EngineRuntime as WASMRuntime,
		},
	};
}
