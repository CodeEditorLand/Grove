//! # WASM::Engine::Runtime::Methods::Construction::New: Create a new WASM runtime with the given configuration
//!
//! ## Contract
//!
//! - Create a new WASM runtime with the given configuration.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Engine::Runtime::Struct;

use crate::WASM::Engine::Runtime::Contract::WASMConfig::Struct as WASMConfig;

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
	/// Create a new WASM runtime with the given configuration.
	///
	/// The sandbox limits are derived from `config`: the per-instance memory
	/// ceiling comes from `memory_limit_mb`, the initial grant is 75% of it,
	/// and every other limit takes its value from [`MemoryLimits::default`].
	/// Use [`Self::NewWithLimits`] to set them explicitly.
	///
	/// # Errors
	///
	/// Returns an error when the derived limits are invalid or the engine
	/// cannot be created.
	pub async fn new(config:WASMConfig) -> Result<Self> {
		let limits = MemoryLimits {
			// Set 75% of max for initial allocation
			initial_memory_mb:(config.memory_limit_mb as f64 * 0.75) as u64,

			max_memory_mb:config.memory_limit_mb,

			..MemoryLimits::default()
		};

		Self::NewWithLimits(config, limits).await
	}
}
