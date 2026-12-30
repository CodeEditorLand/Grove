//! # WASM::Engine::ModuleLoader::Methods::Loading::LoadFromURL: Load a WASM module from a URL
//!
//! ## Contract
//!
//! - Load a WASM module from a URL.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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
		let response =
			tokio::time::timeout(Duration::from_secs(30), reqwest::get(url))
				.await
				.map_err(|_| {
					anyhow::anyhow!(
						"Timed out fetching WASM module from: {}",

						url
					)
				})?
				.context(format!(
					"Failed to fetch WASM module from: {}",

					url
				))?;

		G!(Guard(
			response.status().is_success(),

			anyhow::anyhow!(
				"Failed to fetch WASM module: HTTP {}",

				response.status()
			)
		));

		let wasm_bytes =
			tokio::time::timeout(Duration::from_secs(30), response.bytes())
				.await
				.map_err(|_| {
					anyhow::anyhow!(
						"Timed out reading WASM module from: {}",

						url
					)
				})??;

		self.LoadFromMemory(&wasm_bytes, ModuleSourceType::URL).await
	}
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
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
				Contract::Module::{
					CompiledModule::Struct as CompiledModule,
					ModuleSourceType::Enum as ModuleSourceType,
				},
				Struct,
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
