//! # WASM::Engine::ModuleLoader::Methods::Metadata::UnloadModule: Unload a module
//!
//! ## Contract
//!
//! - Unload a module.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Unload a module
	pub async fn UnloadModule(&self, id:&str) -> Result<bool> {
		let mut loaded = self.loaded_modules.write().await;

		let pos = loaded.iter().position(|m| m.id == id);

		match pos {
			Some(pos) => {
				loaded.remove(pos);

				dev_log!("wasm", "WASM module unloaded: {}", id);

				Ok(true)
			},

			None => Ok(false),
		}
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
