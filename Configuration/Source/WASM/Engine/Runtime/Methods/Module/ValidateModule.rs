//! # WASM::Engine::Runtime::Methods::Module::ValidateModule: Validate a WASM module without compiling
//!
//! ## Contract
//!
//! - Validate a WASM module without compiling.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineRuntime {

	/// Validate a WASM module without compiling
	pub fn ValidateModule(&self, wasm_bytes:&[u8]) -> Result<bool> {
		dev_log!("wasm", "Validating WASM module ({} bytes)", wasm_bytes.len());

		match Module::validate(&self.engine, wasm_bytes) {
			Ok(()) => {
				dev_log!("wasm", "WASM module validation passed");

				Ok(true)
			},

			Err(e) => {
				dev_log!("wasm", "WASM module validation failed: {}", e);

				Ok(false)
			},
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
