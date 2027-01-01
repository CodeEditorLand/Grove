//! # WASM::Engine::Runtime::Methods::Instances::UnregisterInstance: Unregister an instance
//!
//! ## Contract
//!
//! - Unregister an instance.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineRuntime {

	/// Unregister an instance
	pub async fn UnregisterInstance(&self, instance_id:&str) -> Result<bool> {
		let mut instances = self.instances.write().await;

		let pos = instances.iter().position(|id| id == instance_id);

		match pos {
			Some(pos) => {
				instances.remove(pos);

				drop(instances);

				// Release the memory bookkeeping this instance held so a
				// finished extension does not leave its grant counted
				// against the sandbox ceiling.
				let Freed = self
					.memory_manager
					.write()
					.await
					.DeallocateAllForInstance(instance_id);

				if Freed > 0 {
					dev_log!(
						"wasm",

						"Released {} allocation(s) for unregistered instance \
						 {}",
						Freed,

						instance_id
					);
				}

				Ok(true)
			},

			None => Ok(false),
		}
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
