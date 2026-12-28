//! # WASM::Engine::ModuleLoader::Methods::Metadata::Runtime: Get a reference to the underlying WASM runtime
//!
//! ## Contract
//!
//! - Get a reference to the underlying WASM runtime.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Get a reference to the underlying WASM runtime
	pub fn runtime(&self) -> &Arc<WASMRuntime> { &self.runtime }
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
			ModuleLoader::Struct,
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
