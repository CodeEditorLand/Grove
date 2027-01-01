//! # WASM::Engine::Runtime::Methods::Module::CompileModule: Compile a WASM module from bytes
//!
//! ## Contract
//!
//! - Compile a WASM module from bytes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineRuntime {

	/// Compile a WASM module from bytes
	///
	/// # Errors
	///
	/// Returns an error when Wasmtime cannot compile the bytes.
	pub fn CompileModule(&self, wasm_bytes:&[u8]) -> Result<Module> {
		dev_log!("wasm", "Compiling WASM module ({} bytes)", wasm_bytes.len());

		dev_log!("wasm", "WASM module compiled successfully");

		Ok(Module::from_binary(&self.engine, wasm_bytes).map_err(|e| {
			anyhow::anyhow!("Failed to compile WASM module: {}", e)
		})?)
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
