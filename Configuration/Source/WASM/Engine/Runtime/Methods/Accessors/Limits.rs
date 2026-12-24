//! # WASM::Engine::Runtime::Methods::Accessors::Limits: Get the sandbox limits this runtime enforces
//!
//! ## Contract
//!
//! - Get the sandbox limits this runtime enforces.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

impl Struct {
	/// Get the sandbox limits this runtime enforces
	pub fn limits(&self) -> &MemoryLimits { &self.limits }
}
