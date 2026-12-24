//! # WASM::Engine::Runtime::Contract::WASMConfig::Methods::Wasi::GrantWasiArg: Grant one argument to WASI guests
//!
//! ## Contract
//!
//! - Grant one argument to WASI guests.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Engine::Runtime::Contract::WASMConfig::Struct;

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
	/// Grant one argument to WASI guests.
	pub fn GrantWasiArg(&mut self, arg:impl Into<String>) -> &mut Self {
		self.wasi_capabilities.args.push(arg.into());

		self
	}
}
