//! # WASM::Engine::Runtime::Methods::Instances::InstanceCount: Get the number of active instances
//!
//! ## Contract
//!
//! - Get the number of active instances.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Get the number of active instances
	pub async fn InstanceCount(&self) -> usize {
		self.instances.read().await.len()
	}
}

use crate::WASM::Engine::Runtime::Struct;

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
		Engine::MemoryManager::{
			Contract::MemoryLimits::Struct as MemoryLimits,
			Struct as MemoryManagerImpl,
		},
		Limit::{
			DefaultMaxExecutionTimeMilliseconds::Const as DefaultMaxExecutionTimeMilliseconds,
			DefaultMemoryLimitMB::Const as DefaultMemoryLimitMB,
		},
	},
	dev_log,
};
