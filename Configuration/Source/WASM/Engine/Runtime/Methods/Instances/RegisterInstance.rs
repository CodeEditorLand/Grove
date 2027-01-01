//! # WASM::Engine::Runtime::Methods::Instances::RegisterInstance: Register an instance
//!
//! ## Contract
//!
//! - Register an instance.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineRuntime {

	/// Register an instance
	///
	/// # Errors
	///
	/// Returns an error when the registered instance count has reached
	/// `max_instances`.
	pub async fn RegisterInstance(&self, instance_id:String) -> Result<()> {
		let mut instances = self.instances.write().await;

		// Check the configured instance ceiling.
		if instances.len() >= self.limits.max_instances {
			return Err(anyhow::anyhow!(
				"Maximum number of instances exceeded: {} (limit {})",

				instances.len(),

				self.limits.max_instances
			));
		}

		instances.push(instance_id.clone());

		// Release the registry lock before taking the memory-manager lock.
		drop(instances);

		// Apply `initial_memory_mb`: the configured grant becomes this
		// instance's opening allocation.
		self.memory_manager.write().await.ReserveInitialMemory(&instance_id);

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
