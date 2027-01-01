//! # WASM::Engine::Runtime::Methods::Construction::NewWithLimits: Create a new WASM runtime with an explicit sandbox policy
//!
//! ## Contract
//!
//! - Create a new WASM runtime with an explicit sandbox policy.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineRuntime {
	/// Create a new WASM runtime with an explicit sandbox policy.
	///
	/// `limits` is authoritative: [`Self::CreateStore`] installs
	/// `max_memory_mb`, `max_table_size`, `max_memories`, `max_tables` and
	/// `max_instances` into the store's `StoreLimits`, so those are the
	/// ceilings Wasmtime enforces. `initial_memory_mb` is booked as each
	/// registered instance's opening allocation in the memory manager.
	///
	/// # Errors
	///
	/// Returns an error when `limits.validate()` fails or the engine cannot be
	/// created.
	pub async fn NewWithLimits(
		config: WASMConfig,

		limits: MemoryLimits,
	) -> Result<Self> {
		dev_log!("wasm", "Creating WASM runtime with config: {:?}", config);

		limits.validate().map_err(|e| {
			anyhow::anyhow!("Invalid WASM memory limits: {}", e)
		})?;

		// Two independent sources can name the memory ceiling; say so when
		// they disagree instead of letting one silently win.
		if limits.max_memory_mb != config.memory_limit_mb {
			dev_log!(
				"wasm",
				"warn: sandbox ceiling ({} MiB) differs from \
				 WASMConfig::memory_limit_mb ({} MiB); the sandbox limits win",
				limits.max_memory_mb,
				config.memory_limit_mb
			);
		}

		// Build the WASMtime engine
		let engine_config = wasmtime::Config::new();

		let engine_config = config.ApplyToEngineBuilder(engine_config)?;

		let engine = Engine::new(&engine_config).map_err(|e| {
			anyhow::anyhow!("Failed to create WASMtime engine: {}", e)
		})?;

		// Initialize memory manager
		let memory_manager =
			Arc::new(RwLock::new(MemoryManagerImpl::new(limits.clone())));

		let epoch_ticker_stop = Arc::new(AtomicBool::new(false));

		let ticker_keepalive = Arc::new(());

		// Drive Wasmtime's epoch counter on a wall-clock ticker so that the
		// per-store epoch deadline installed in `CreateStore` is actually
		// reached. The task holds only a `Weak` keepalive and a stop flag, so
		// it exits when the last runtime handle drops or `shutdown()` is
		// called; its lifetime is therefore tied to the engine it drives.
		match (
			config.max_execution_time_ms != 0,
			Hosted::Execution::Runtime::Current(),
		) {
			(true, Some(_handle)) => {
				let tick_engine = engine.clone();

				let tick_stop = Arc::clone(&epoch_ticker_stop);

				let tick_keepalive = Arc::downgrade(&ticker_keepalive);

				let _ = Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						let mut ticker = tokio::time::interval(
							Duration::from_millis(EpochTickMilliseconds),
						);

						// A suspended process must not burst catch-up ticks on
						// wake: that would advance the epoch many times at once
						// and expire deadlines that had not actually elapsed.
						ticker.set_missed_tick_behavior(
							tokio::time::MissedTickBehavior::Delay,
						);

						// `interval` fires immediately once; consume that tick
						// so the epoch only advances with real elapsed time.
						ticker.tick().await;

						loop {
							ticker.tick().await;

							if tick_stop.load(Ordering::Relaxed)
								|| tick_keepalive.upgrade().is_none()
							{
								dev_log!("wasm", "epoch ticker stopping");

								break;
							}

							tick_engine.increment_epoch();
						}
					},
				);

				dev_log!(
					"wasm",
					"epoch ticker started ({}ms ticks)",
					EpochTickMilliseconds
				);
			},

			(true, None) => {
				// No reactor to drive the ticker: degrade gracefully. Fuel
				// metering still bounds executed instructions.
				dev_log!(
					"wasm",
					"warn: no tokio runtime available for epoch ticker; \
					 wall-clock bound falls back to fuel only"
				);
			},

			(false, _) => {
				// No wall-clock budget: `CreateStore` installs `u64::MAX`
				// epoch ticks, so there is nothing for a ticker to advance.
				// Skip the timer task entirely (no periodic wakeup per
				// runtime).
				dev_log!(
					"wasm",
					"max_execution_time_ms is 0; epoch ticker not started"
				);
			},
		}

		dev_log!("wasm", "WASM runtime created successfully");

		Ok(Self {
			config,
			engine,
			epoch_ticker_stop,
			instances: Arc::new(RwLock::new(Vec::new())),
			limits,
			memory_manager,
			ticker_keepalive,
		})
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
				Contract::{
					EpochTickMilliseconds::Const as EpochTickMilliseconds,
					WASMConfig::WASMConfiguration as WASMConfig,
				},
				EngineRuntime,
			},
		},
		Limit::{
			DefaultMaxExecutionTimeMilliseconds::Const as DefaultMaxExecutionTimeMilliseconds,
			DefaultMemoryLimitMB::Const as DefaultMemoryLimitMB,
		},
	},
	dev_log,
};
