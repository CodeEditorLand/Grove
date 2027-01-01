//! # WASM::Engine::ModuleLoader::Support::CompileBytesWithOptions: Validate and compile WASM bytes with explicit load options
//!
//! ## Contract
//!
//! - Validate and compile WASM bytes with explicit load options.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Validate and compile WASM bytes with explicit load options.
pub(in crate::WASM::Engine::ModuleLoader) fn Fn(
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

	// `Module::from_binary` validates the whole binary as part of translation,
	// so a separate `ValidateModule` pass would decode and type-check the
	// module twice. Compile once; when the caller asked for validation, keep
	// the validation-specific error text on failure.
	match runtime.CompileModule(wasm_bytes) {
		Ok(module) => Ok(module),

		Err(error) => {
			if options.validate {
				Err(anyhow::anyhow!("WASM module validation failed: {}", error))
			} else {
				Err(error)
			}
		},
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
			ModuleLoader::Contract::Options::ModuleLoadOptions::OptionsModuleLoadOptions as ModuleLoadOptions,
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
