//! # WASM::Engine::ModuleLoader::Contract::Options::MaxOptionRuntimes: Maximum number of distinct per-option runtimes retained by one loader
//!
//! ## Contract
//!
//! - Maximum number of distinct per-option runtimes retained by one loader.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Maximum number of distinct per-option runtimes retained by one loader.
pub(in crate::WASM::Engine::ModuleLoader) const Const:usize = 8;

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
		Engine::Runtime::{
			Contract::{
				StoreData::Struct as StoreData,
				WASMConfig::Struct as WASMConfig,
			},
			Struct as WASMRuntime,
		},
	},
	dev_log,
};
