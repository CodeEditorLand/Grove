//! # WASM::Engine::Runtime::Contract::WASMConfig::Methods::Configuration::ApplyToEngineBuilder: Apply this configuration to a WASMtime engine builder
//!
//! ## Contract
//!
//! - Apply this configuration to a WASMtime engine builder.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WASMConfiguration {

	/// Apply this configuration to a WASMtime engine builder
	pub(in crate::WASM::Engine::Runtime) fn ApplyToEngineBuilder(
		&self,

		mut builder:wasmtime::Config,
	) -> Result<wasmtime::Config> {
		// Disable the component model; modules are core WASM only.
		builder.wasm_component_model(false);

		// WASI has no engine-level switch: `wasi_snapshot_preview1` imports
		// resolve only when the linker carries them, so the flag is honoured
		// in `CreateLinker` through
		// `wasmtime_wasi::p1::add_to_linker_sync`. Logging it here keeps the
		// engine-side view of the configuration honest.
		if self.enable_wasi {
			dev_log!(
				"wasm",

				"[WASMRuntime] WASI support enabled, imports added in \
				 CreateLinker"
			);
		}

		// Enable fuel metering for execution limits
		if self.enable_fuel_metering {
			builder.consume_fuel(true);
		}

		// Enable epoch interruption so a wall-clock deadline can trap a guest
		// that blocks inside a host import (fuel only bounds executed
		// instructions and cannot interrupt a blocked host call).
		builder.epoch_interruption(true);

		// Disable multi-memory.
		builder.wasm_multi_memory(false);

		// Enable multi-threading if allowed
		builder.wasm_threads(self.allow_threads);

		// Wasmtime has no switch that lets a guest address host memory: guests
		// only reach their own linear memory, and a custom memory creator
		// changes how that linear memory is backed rather than granting host
		// access. Say so instead of letting the flag look enforced.
		if self.allow_host_memory {
			dev_log!(
				"wasm",

				"warn: allow_host_memory requested but wasmtime guests cannot \
				 address host memory; the flag has no effect"
			);
		}

		// Enable reference types
		builder.wasm_reference_types(true);

		// Enable SIMD if available
		builder.wasm_simd(true);

		// Enable bulk memory operations
		builder.wasm_bulk_memory(true);

		// Enable debugging in debug builds
		if self.enable_debug {
			builder.debug_info(true);

			builder.wasm_backtrace_details(WasmBacktraceDetails::Enable);
		}

		// `optimized` is an engine-level Cranelift setting; a caller that
		// wants a different level gets a runtime built with that config (the
		// module loader selects one per `ModuleLoadOptions`).
		builder.cranelift_opt_level(match self.optimized {
			true => OptLevel::Speed,

			false => OptLevel::None,
		});

		// wasmtime 52's Config has no lazy-compilation switch: modules are
		// compiled eagerly. Say so instead of pretending the flag took effect.
		if self.lazy_compilation {
			dev_log!(
				"wasm",

				"warn: lazy_compilation requested but wasmtime 52 compiles \
				 modules eagerly; the flag is advisory"
			);
		}

		// The compilation cache is an engine-wide wasmtime facility. The cache
		// directory must be absolute; resolve a relative path against the
		// process working directory so the configuration is usable as written.
		if self.enable_cache {
			let mut cache_config = CacheConfig::new();

			if let Some(directory) = &self.cache_dir {
				cache_config.with_directory(match directory.is_absolute() {
					true => directory.clone(),

					false => {
						std::env::current_dir()
							.map(|cwd| cwd.join(directory))
							.map_err(|error| {
							anyhow::anyhow!(
								"Cannot resolve cache directory {:?}: {}",

								directory,

								error
							)
						})?
					},
				});
			}

			builder.cache(Some(Cache::new(cache_config).map_err(|error| {
				anyhow::anyhow!(
					"Failed to create wasmtime compilation cache: {}",

					error
				)
			})?));
		}

		Ok(builder)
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
