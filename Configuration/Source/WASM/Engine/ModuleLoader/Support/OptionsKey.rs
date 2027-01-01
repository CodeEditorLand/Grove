//! # WASM::Engine::ModuleLoader::Support::OptionsKey: Key for the engine-affecting subset of `ModuleLoadOptions`
//!
//! ## Contract
//!
//! - Key for the engine-affecting subset of `ModuleLoadOptions`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Key for the engine-affecting subset of `ModuleLoadOptions`.
pub(in crate::WASM::Engine::ModuleLoader) fn Fn(
	options:&ModuleLoadOptions,
) -> String {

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
