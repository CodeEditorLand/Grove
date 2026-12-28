//! # Transport::Channel::WASMTransport::Methods::Execution::LoadModule: Load a WASM module: compile it, instantiate it in a fresh store and
//!
//! ## Contract
//!
//! - Load a WASM module: compile it, instantiate it in a fresh store and record
//!   its metadata and instance atomically.
//!
//! ## Limits
//!
//! - A failed metadata or instance insertion rolls back the other registry so a
//!   module is never listed without its live instance.

impl Struct {

	/// Load a WASM module: compile it, instantiate it in a fresh store and
	/// record its metadata.
	///
	/// # Errors
	///
	/// Returns an error when the module id is already loaded, the bytes do not
	/// compile, or instantiation fails.
	pub async fn LoadModule(
		&self,

		module_id:&str,

		wasm_bytes:&[u8],
	) -> anyhow::Result<()> {
		if self
			.modules
			.lock()
			.map(|Modules| Modules.contains_key(module_id))
			.unwrap_or(false)

		{
			return Err(anyhow::anyhow!(
				"Module already loaded: {}",

				module_id
			));
		}

		let Module = self.runtime.CompileModule(wasm_bytes)?;

		let mut Store = self.runtime.CreateStore()?;

		let Linker = self.runtime.CreateLinker(false)?;

		let Instance =
			Linker.instantiate(&mut Store, &Module).map_err(|e| {
				anyhow::anyhow!(
					"Failed to instantiate module {}: {}",

					module_id,

					e
				)
			})?;

		let mut Modules = self
			.modules
			.lock()
			.map_err(|_| anyhow::anyhow!("Module registry lock poisoned"))?;

		// Re-check under the lock: two concurrent loads of the same id must not
		// both pass the fast-path check above and overwrite one another.
		if Modules.contains_key(module_id) {
			return Err(anyhow::anyhow!(
				"Module already loaded: {}",

				module_id
			));
		}

		let mut Instances = self.instances.lock().map_err(|_| {
			anyhow::anyhow!("Module instance registry lock poisoned")
		})?;

		if Instances.contains_key(module_id) {
			return Err(anyhow::anyhow!(
				"Module instance already registered: {}",

				module_id
			));
		}

		let loaded_at = std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|d| d.as_secs())
			.unwrap_or(0);

		if Modules
			.insert(
				module_id.to_string(),

				WASMModuleInfo {
					function_stats:HashMap::new(),
					id:module_id.to_string(),
					loaded_at,
					name:Some(module_id.to_string()),
					path:None,
				},
			)
			.is_some()

		{
			return Err(anyhow::anyhow!(
				"Failed to record metadata for module {}: id already present",

				module_id
			));
		}

		if Instances
			.insert(
				module_id.to_string(),

				ModuleInstance { instance:Instance, store:Store },
			)
			.is_some()

		{
			// Roll back the metadata so a failed registration never leaves a
			// module listed without its live instance.
			let _ = Modules.remove(module_id);

			return Err(anyhow::anyhow!(
				"Failed to register instance for module {}",

				module_id
			));
		}

		Ok(())
	}
}

use std::{
	collections::HashMap,
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
};

use async_trait::async_trait;

use base64::Engine;

use bbtree::unsync::BBTreeMap;

use bytes::Bytes;

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use crate::{
	Transport::{
		Channel::WASMTransport::{
			Contract::{
				ModuleInstance::Struct as ModuleInstance,
				WASMModuleInfo::Struct as WASMModuleInfo,
			},
			Struct,
		},
		Strategy::{
			TransportStats::Struct as TransportStats,
			TransportStrategy::Trait as TransportStrategy,
			TransportType::Enum as TransportType,
		},
		TransportConfig::Struct as TransportConfig,
	},
	WASM::{
		Bridge::{
			GuestMemory::Store::StoreInstance::Struct as StoreInstance,
			HostBridge::{
				Codec::{
					MarshalArgsWithGuest::Fn as MarshalArgsWithGuest,
					UnmarshalReturn::Fn as UnmarshalReturn,
				},
				Struct as HostBridgeImpl,
			},
		},
		Engine::{
			MemoryManager::{
				Contract::MemoryLimits::Struct as MemoryLimits,
				Struct as MemoryManagerImpl,
			},
			Runtime::{
				Contract::{
					StoreData::Struct as StoreData,
					WASMConfig::Struct as WASMConfig,
				},
				Struct as WASMRuntime,
			},
		},
		WASMStats::Struct as WASMStats,
	},
	dev_log,
};
