//! # WASM::Engine::ModuleLoader::Methods::Loading::FinishLoad: Extract the metadata for a compiled module and record it as loaded
//!
//! ## Contract
//!
//! - Extract the metadata for a compiled module and record it as loaded.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Extract the metadata for a compiled module and record it as loaded
	///
	/// Shared by every load entry point so the metadata shape and the
	/// bookkeeping cannot drift between "from file", "from memory" and
	/// "from url".
	pub(in crate::WASM::Engine::ModuleLoader) async fn FinishLoad(
		&self,

		wasm_bytes:&[u8],

		module:Module,

		runtime:Arc<WASMRuntime>,

		options:ModuleLoadOptions,

		source_type:ModuleSourceType,

		path:Option<PathBuf>,
	) -> Result<CompiledModule> {
		// Extract module information
		let module_info = self.ExtractModuleInfo(&module);

		// Create module wrapper
		let wasm_module = WASMModule {
			compiled_at:std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)?
				.as_secs(),

			exported_functions:module_info.exports.functions,

			exported_memories:module_info.exports.memories,

			exported_tables:module_info.exports.tables,

			hash:self.ComputeHash(wasm_bytes),

			id:GenerateModuleID(&module_info.name),

			imports:module_info.imports,

			name:module_info.name,

			path,

			size:wasm_bytes.len(),

			source_type,
		};

		// Store the module
		let mut loaded = self.loaded_modules.write().await;

		loaded.push(wasm_module.clone());

		dev_log!("wasm", "WASM module loaded successfully: {}", wasm_module.id);

		Ok(CompiledModule { metadata:wasm_module, module, options, runtime })
	}
}

use crate::WASM::Engine::ModuleLoader::Struct;

use crate::WASM::Engine::ModuleLoader::Contract::Module::WASMModule::Struct as WASMModule;
use crate::WASM::Engine::ModuleLoader::Contract::Module::ModuleSourceType::Enum as ModuleSourceType;
use crate::WASM::Engine::ModuleLoader::Contract::Module::CompiledModule::Struct as CompiledModule;
use crate::WASM::Engine::ModuleLoader::Contract::Options::ModuleLoadOptions::Struct as ModuleLoadOptions;
use crate::WASM::Engine::ModuleLoader::Contract::Instance::Exports::Struct as Exports;
use crate::WASM::Engine::ModuleLoader::Support::GenerateModuleID::Fn as GenerateModuleID;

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
