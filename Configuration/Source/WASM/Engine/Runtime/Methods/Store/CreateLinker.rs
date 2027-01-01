//! # WASM::Engine::Runtime::Methods::Store::CreateLinker: Create a linker for the runtime
//!
//! ## Contract
//!
//! - Create a linker for the runtime.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineRuntime {

	/// Create a linker for the runtime.
	///
	/// The linker is typed on [`StoreData`] rather than generic over `T`: the
	/// WASI imports project from the store's data through a closure from
	/// `&mut T` to `&mut WasiP1Ctx`, which only a concrete data type can
	/// provide.
	///
	/// The synchronous WASI variants are deliberate. This engine does not
	/// enable Wasmtime's async support, and activation calls guests through
	/// `Func::call` on a blocking thread, so async host functions would be the
	/// wrong side of the store's mode.
	///
	/// # Errors
	///
	/// Returns an error when the WASI preview1 imports cannot be added to the
	/// linker.
	pub fn CreateLinker(
		&self,

		async_support:bool,
	) -> Result<Linker<StoreData>> {
		let mut linker = Linker::new(&self.engine);

		// `enable_wasi` is observable exactly here. With the flag on, the
		// linker carries `wasi_snapshot_preview1` and a guest that imports it
		// instantiates; with the flag off, the same guest fails with "unknown
		// import" rather than silently running without the interface it asked
		// for.
		if self.config.enable_wasi {
			(match async_support {
				true => {
					p1::add_to_linker_async(
						&mut linker,

						|data:&mut StoreData| &mut data.wasi,
					)
				},

				false => {
					p1::add_to_linker_sync(
						&mut linker,

						|data:&mut StoreData| &mut data.wasi,
					)
				},
			})
			.map_err(|e| {
				anyhow::anyhow!(
					"Failed to add WASI preview1 imports to the linker: {}",

					e
				)
			})?;

			dev_log!(
				"wasm",

				"[WASMRuntime] WASI preview1 imports added to linker ({})",

				match async_support {
					true => "async",

					false => "sync",
				}
			);
		}

		// Configure async support
		if async_support {
			linker.allow_shadowing(true);
		}

		Ok(linker)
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
			Runtime::{
				Contract::StoreData::ContractStoreData as StoreData,
				EngineRuntime,
				EngineRuntime as WASMRuntime,
			},
		},
		Limit::{
			DefaultMaxExecutionTimeMilliseconds::Const as DefaultMaxExecutionTimeMilliseconds,
			DefaultMemoryLimitMB::Const as DefaultMemoryLimitMB,
		},
	},
	dev_log,
};
