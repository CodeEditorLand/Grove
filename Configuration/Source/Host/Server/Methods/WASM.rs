//! # Host::Server::Methods::WASM: load and unload WASM modules through the loader
//!
//! ## Contract
//!
//! - `Struct::LoadWASMModule(<WasmModuleRequest>) -> WasmModuleResponse`:
//!   builds a runtime from the request's limits, falling back to the host
//!   runtime's limits for zero/false fields; compiles the bytes through
//!   `ModuleLoader::LoadFromMemory`; stores the loader, module id and exports
//!   keyed by `extension_id.id` (or the assigned module id when the request
//!   carries no extension id); reports `loaded`, `module_id`, `memory_used_mb`,
//!   `exported_functions` and `error_message`.
//! - `Struct::UnloadWASMModule(<id>) -> Result<bool>`: removes the stored
//!   loader and unloads its module record.
//!
//! ## Limits
//!
//! - `memory_used_mb` is the compiled module size rounded up to whole MB, not
//!   the live linear-memory footprint.
//! - A failed load returns `loaded = false` with `error_message` instead of a
//!   gRPC error, matching the wire message's own failure fields.
//! - Loaded modules are only compiled and recorded; the adapter does not
//!   instantiate them. Extension activation instantiates through the host.

impl HostServer {
	/// Compile and record a WASM module for the request's extension.
	pub(in crate::Host::Server) async fn LoadWASMModule(
		&self,

		request: WasmModuleRequest,
	) -> WasmModuleResponse {
		if request.wasm_bytes.is_empty() {
			return WasmModuleResponse {
				error_message: "LoadWASMModule requires wasm_bytes".to_string(),

				loaded: false,

				..Default::default()
			};
		}

		let mut config = self.host.WASMRuntime().config().clone();

		if request.memory_limit_mb > 0 {
			config.memory_limit_mb = request.memory_limit_mb;
		}

		if request.max_execution_time_ms > 0 {
			config.max_execution_time_ms = request.max_execution_time_ms;
		}

		if request.enable_wasi {
			config.enable_wasi = true;
		}

		let runtime = match WASMRuntime::new(config.clone()).await {
			Ok(runtime) => Arc::new(runtime),

			Err(error) => {
				return WasmModuleResponse {
					error_message: format!(
						"failed to create WASM runtime: {}",
						error
					),

					loaded: false,

					..Default::default()
				};
			},
		};

		let loader = ModuleLoaderImpl::new(Arc::clone(&runtime), config);

		match loader
			.LoadFromMemory(&request.wasm_bytes, ModuleSourceType::Memory)
			.await
		{
			Ok(compiled) => {
				let metadata = compiled.metadata.clone();

				let exported_functions = metadata.exported_functions.clone();

				let memory_used_mb =
					(metadata.size as u64).div_ceil(1024 * 1024);

				let key = request
					.extension_id
					.as_ref()
					.map(|identifier| identifier.id.trim().to_string())
					.filter(|id| !id.is_empty())
					.unwrap_or_else(|| metadata.id.clone());

				self.modules.lock().await.insert(
					key,
					LoadedModule {
						exported_functions: exported_functions.clone(),

						loader,

						module_id: metadata.id.clone(),
					},
				);

				WasmModuleResponse {
					error_message: String::new(),

					exported_functions,

					loaded: true,

					memory_used_mb,

					module_id: metadata.id.clone(),

					..Default::default()
				}
			},

			Err(error) => {
				WasmModuleResponse {
					error_message: error.to_string(),

					loaded: false,

					..Default::default()
				}
			},
		}
	}

	/// Unload the module previously loaded for `extension_id`.
	pub(in crate::Host::Server) async fn UnloadWASMModule(
		&self,

		extension_id: &str,
	) -> anyhow::Result<bool> {
		let loaded = self.modules.lock().await.remove(extension_id);

		match loaded {
			Some(loaded) => {
				Ok(loaded.loader.UnloadModule(&loaded.module_id).await?)
			},

			None => Ok(false),
		}
	}
}

use std::sync::Arc;

use crate::{
	Host::Server::{HostServer, LoadedModule},
	Transport::Channel::gRPCTransport::Generated::{
		WasmModuleRequest,
		WasmModuleResponse,
	},
	WASM::Engine::{
		ModuleLoader::{
			Contract::Module::ModuleSourceType::ModuleModuleSourceType as ModuleSourceType,
			EngineModuleLoader as ModuleLoaderImpl,
		},
		Runtime::EngineRuntime as WASMRuntime,
	},
};
