//! # WASM::Engine::ModuleLoader::Methods::Runtime::ComputeHash: Compute a hash of the WASM bytes for caching
//!
//! ## Contract
//!
//! - Compute a hash of the WASM bytes for caching.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Compute a hash of the WASM bytes for caching
	pub(in crate::WASM::Engine::ModuleLoader) fn ComputeHash(
		&self,

		wasm_bytes:&[u8],
	) -> Option<String> {
		Some(ComputeHashValue(wasm_bytes))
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
		Bridge::FunctionExport::Struct as FunctionExportImpl,
		Engine::{
			ModuleLoader::{
				Struct,
				Support::ComputeHashValue::Fn as ComputeHashValue,
			},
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
