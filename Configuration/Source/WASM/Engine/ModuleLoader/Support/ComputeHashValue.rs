//! # WASM::Engine::ModuleLoader::Support::ComputeHashValue: Content hash of WASM bytes used as the loader-cache key
//!
//! ## Contract
//!
//! - Content hash of WASM bytes used as the loader-cache key.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

/// Content hash of WASM bytes used as the loader-cache key.
pub(in crate::WASM::Engine::ModuleLoader) fn Fn(wasm_bytes:&[u8]) -> String {
	use std::{
		collections::hash_map::DefaultHasher,
		hash::{Hash, Hasher},
	};

	let mut hasher = DefaultHasher::new();

	wasm_bytes.hash(&mut hasher);

	format!("{:x}", hasher.finish())
}
