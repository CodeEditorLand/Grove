//! # WASM::Engine::Runtime::Methods::Accessors::MemoryManager: Get the memory manager
//!
//! ## Contract
//!
//! - Get the memory manager.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineRuntime {

	/// Get the memory manager
	pub fn MemoryManager(&self) -> Arc<RwLock<MemoryManagerImpl>> {
		Arc::clone(&self.memory_manager)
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
