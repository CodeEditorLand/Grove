//! # WASM::Engine::ModuleLoader::Methods::Loading::FinishLoad: Extract the metadata for a compiled module and record it as loaded
//!
//! ## Contract
//!
//! - Extract the metadata for a compiled module and record it as loaded.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineModuleLoader {
	/// Extract the metadata for a compiled module and record it as loaded
	///
	/// Shared by every load entry point so the metadata shape and the
	/// bookkeeping cannot drift between "from file", "from memory" and
	/// "from url".
	pub(in crate::WASM::Engine::ModuleLoader) async fn FinishLoad(
		&self,

		wasm_bytes: &[u8],

		content_hash: String,

		module: Module,

		runtime: Arc<WASMRuntime>,

		options: ModuleLoadOptions,

		source_type: ModuleSourceType,

		path: Option<PathBuf>,
	) -> Result<CompiledModule> {
		// Extract module information
		let module_info = self.ExtractModuleInfo(&module);

		// Create module wrapper
		let wasm_module = WASMModule {
			compiled_at: Hosted::Time::Unix_Millis::Checked(
				Hosted::Time::System_Clock::System_Clock::System_Time_Now(),
			)
			.map(|Millis| Millis / 1000)
			.ok_or_else(|| {
				anyhow::anyhow!("system clock is before the Unix epoch")
			})?,

			exported_functions: module_info.exports.functions,

			exported_memories: module_info.exports.memories,

			exported_tables: module_info.exports.tables,

			hash: Some(content_hash),

			id: GenerateModuleID(&module_info.name),

			imports: module_info.imports,

			name: module_info.name,

			path,

			size: wasm_bytes.len(),

			source_type,
		};

		// Store the module
		let mut loaded = self.loaded_modules.write().await;

		loaded.push(wasm_module.clone());

		dev_log!("wasm", "WASM module loaded successfully: {}", wasm_module.id);

		Ok(CompiledModule { metadata: wasm_module, module, options, runtime })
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
			ModuleLoader::{
				Contract::{
					Instance::Exports::InstanceExports as Exports,
					Module::{
						CompiledModule::ModuleCompiledModule as CompiledModule,
						ModuleSourceType::ModuleModuleSourceType as ModuleSourceType,
						WASMModule::ModuleWASMModule as WASMModule,
					},
					Options::ModuleLoadOptions::OptionsModuleLoadOptions as ModuleLoadOptions,
				},
				EngineModuleLoader,
				Support::GenerateModuleID::Fn as GenerateModuleID,
			},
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
