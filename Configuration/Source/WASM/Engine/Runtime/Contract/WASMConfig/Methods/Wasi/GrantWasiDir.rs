//! # WASM::Engine::Runtime::Contract::WASMConfig::Methods::Wasi::GrantWasiDir: Grant one host directory to WASI guests
//!
//! ## Contract
//!
//! - Grant one host directory to WASI guests.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WASMConfiguration {

	/// Grant one host directory to WASI guests.
	pub fn GrantWasiDir(
		&mut self,

		host_path:impl Into<PathBuf>,

		guest_path:impl Into<String>,

		read_write:bool,
	) -> &mut Self {
		self.wasi_capabilities.preopened_dirs.push(WasiPreopenDir {
			guest_path:guest_path.into(),

			host_path:host_path.into(),

			read_write,
		});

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
			Runtime::Contract::{
				WASMConfig::WASMConfiguration,
				WasiPreopenDir::WasiPreopenDirectory as WasiPreopenDir,
			},
		},
		Limit::{
			DefaultMaxExecutionTimeMilliseconds::Const as DefaultMaxExecutionTimeMilliseconds,
			DefaultMemoryLimitMB::Const as DefaultMemoryLimitMB,
		},
	},
	dev_log,
};
