//! # WASM::Engine::Runtime::Contract::WASMConfig::Methods::Wasi::InheritWasiEnv: Let WASI guests inherit the host process environment
//!
//! ## Contract
//!
//! - Let WASI guests inherit the host process environment.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WASMConfiguration {

	/// Let WASI guests inherit the host process environment.
	pub fn InheritWasiEnv(&mut self) -> &mut Self {
		self.wasi_capabilities.inherit_env = true;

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
