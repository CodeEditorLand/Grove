//! # WASM::Engine::ModuleLoader::Methods::Loading::LoadFromURL: Load a WASM module from a URL
//!
//! ## Contract
//!
//! - Load a WASM module from a URL.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Engine::ModuleLoader::Struct;

use crate::WASM::Engine::ModuleLoader::Contract::Module::ModuleSourceType::Enum as ModuleSourceType;
use crate::WASM::Engine::ModuleLoader::Contract::Module::CompiledModule::Struct as CompiledModule;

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

impl Struct {
	/// Load a WASM module from a URL
	///
	/// # Errors
	///
	/// Returns an error when the HTTP fetch fails, the response status is not
	/// successful, or loading the fetched bytes fails.
	pub async fn LoadFromURL(&self, url:&str) -> Result<CompiledModule> {
		dev_log!("wasm", "Loading WASM module from URL: {}", url);

		// Fetch the module
		let response = reqwest::get(url)
			.await
			.context(format!("Failed to fetch WASM module from: {}", url))?;

		G!(Guard(
			response.status().is_success(),
			anyhow::anyhow!(
				"Failed to fetch WASM module: HTTP {}",
				response.status()
			)
		));

		let wasm_bytes = response.bytes().await?;

		self.LoadFromMemory(&wasm_bytes, ModuleSourceType::URL).await
	}
}
