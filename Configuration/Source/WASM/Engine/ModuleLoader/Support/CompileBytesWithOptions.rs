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

	// Validate if option is set
	if options.validate && !runtime.ValidateModule(wasm_bytes)? {
		return Err(anyhow::anyhow!("WASM module validation failed"));
	}

	runtime.CompileModule(wasm_bytes)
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
			ModuleLoader::Contract::Options::ModuleLoadOptions::Struct as ModuleLoadOptions,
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
