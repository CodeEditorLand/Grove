//! # WASM::Engine::Runtime::Methods::Instances::Shutdown: Shutdown the runtime and cleanup resources
//!
//! ## Contract
//!
//! - Shutdown the runtime and cleanup resources.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineRuntime {

	/// Shutdown the runtime and cleanup resources
	pub async fn shutdown(&self) -> Result<()> {
		dev_log!("wasm", "Shutting down WASM runtime");

		// End the epoch ticker's lifetime along with the engine it drives.
		self.epoch_ticker_stop.store(true, Ordering::Relaxed);

		let InstanceCount = self.InstanceCount().await;

		if InstanceCount > 0 {
			dev_log!(
				"wasm",

				"warn: shutting down with {} active instances",

				InstanceCount
			);
		}

		// Release the memory manager's bookkeeping for every live instance.
		let InstanceIDs = self.instances.read().await.clone();

		{
			let mut MemoryManager = self.memory_manager.write().await;

			for ID in &InstanceIDs {
				let Freed = MemoryManager.DeallocateAllForInstance(ID);

				if Freed > 0 {
					dev_log!(
						"wasm",

						"Released {} allocation(s) for instance {}",

						Freed,

						ID
					);
				}
			}
		}

		// Clear instances
		self.instances.write().await.clear();

		dev_log!("wasm", "WASM runtime shutdown complete");

		Ok(())
	}
}

use std::{
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
	time::Duration,
};

use anyhow::Result;

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use wasmtime::{
	Cache,
	CacheConfig,
	Engine,
	Instance,
	Linker,
	Module,
	OptLevel,
	Store,
	StoreLimits,
	StoreLimitsBuilder,
	WasmBacktraceDetails,
};

use wasmtime_wasi::{
	FsPerms,
	WasiCtxBuilder,
	p1::{self, WasiP1Ctx},
};

use crate::{
	WASM::{
		Engine::{
			MemoryManager::{
				Contract::MemoryLimits::ContractMemoryLimits as MemoryLimits,
				EngineMemoryManager as MemoryManagerImpl,
			},
			Runtime::EngineRuntime,
		},
		Limit::{
			DefaultMaxExecutionTimeMilliseconds::Const as DefaultMaxExecutionTimeMilliseconds,
			DefaultMemoryLimitMB::Const as DefaultMemoryLimitMB,
		},
	},
	dev_log,
};
