//! # WASM::Engine::Runtime::Contract::WASMConfig::Methods::Wasi::GrantWasiEnv: Grant one environment variable to WASI guests
//!
//! ## Contract
//!
//! - Grant one environment variable to WASI guests.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WASMConfiguration {

	/// Grant one environment variable to WASI guests.
	pub fn GrantWasiEnv(
		&mut self,

		key:impl Into<String>,

		value:impl Into<String>,
	) -> &mut Self {
		self.wasi_capabilities.env.push((key.into(), value.into()));

		self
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
			Runtime::Contract::WASMConfig::WASMConfiguration,
		},
		Limit::{
			DefaultMaxExecutionTimeMilliseconds::Const as DefaultMaxExecutionTimeMilliseconds,
			DefaultMemoryLimitMB::Const as DefaultMemoryLimitMB,
		},
	},
	dev_log,
};
