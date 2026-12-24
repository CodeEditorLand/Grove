//! # WASM::Engine::Runtime::Methods::Store::CreateStore: Create a new WASM store with limits
//!
//! ## Contract
//!
//! - Create a new WASM store with limits.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Engine::Runtime::Struct;

use crate::WASM::Engine::Runtime::Contract::EpochTickMilliseconds::Const as EpochTickMilliseconds;
use crate::WASM::Engine::Runtime::Contract::StoreData::Struct as StoreData;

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
	/// Create a new WASM store with limits
	///
	/// # Errors
	///
	/// Returns an error when a configured WASI preopened directory cannot be
	/// opened or the fuel limit cannot be set.
	pub fn CreateStore(&self) -> Result<Store<StoreData>> {
		// The configured limits are the enforced ones. `StoreLimits` is where
		// the sandbox becomes real: `instances`, `tables` and `memories` are
		// checked at instantiation (`StoreOpaque::bump_resource_counts`), and
		// `memory_size` / `table_elements` are checked whenever a memory or
		// table is created or grown through the `ResourceLimiter`.
		let memory_size =
			usize::try_from(self.limits.MaxMemoryBytes()).unwrap_or(usize::MAX);

		// The limiter and the WASI context share one store data value, so this
		// is the single place that builds both: a store never exists without
		// its limiter installed, and never without the WASI context its linker
		// imports project from.
		let capabilities = &self.config.wasi_capabilities;

		let mut wasi_builder = WasiCtxBuilder::new();

		if capabilities.inherit_stdio {
			wasi_builder.inherit_stdio();
		}

		if capabilities.inherit_env {
			wasi_builder.inherit_env();
		}

		if !capabilities.env.is_empty() {
			wasi_builder.envs(capabilities.env.as_slice());
		}

		if capabilities.inherit_args {
			wasi_builder.inherit_args();
		}

		if !capabilities.args.is_empty() {
			wasi_builder.args(capabilities.args.as_slice());
		}

		if capabilities.allow_network {
			wasi_builder.inherit_network();

			wasi_builder.allow_tcp(true);

			wasi_builder.allow_udp(true);

			wasi_builder.allow_ip_name_lookup(true);
		}

		for directory in &capabilities.preopened_dirs {
			let permissions = match directory.read_write {
				true => FsPerms::ReadWrite,

				false => FsPerms::ReadOnly,
			};

			wasi_builder
				.preopened_dir(
					&directory.host_path,
					&directory.guest_path,
					permissions,
				)
				.map_err(|error| {
					anyhow::anyhow!(
						"Failed to preopen WASI directory {:?} at {:?}: {}",
						directory.host_path,
						directory.guest_path,
						error
					)
				})?;
		}

		let data = StoreData {
			limits:StoreLimitsBuilder::new()
				.memory_size(memory_size)
				.table_elements(self.limits.max_table_size as usize)
				.instances(self.limits.max_instances)
				.memories(self.limits.max_memories)
				.tables(self.limits.max_tables)
				.build(),

			wasi:wasi_builder.build_p1(),
		};

		let mut store = Store::new(&self.engine, data);

		// Install the ResourceLimiter accessor. `StoreData::limits` implements
		// `ResourceLimiter`, but Wasmtime only enforces the configured
		// memory/table/instance ceilings once this is called.
		store.limiter(|data:&mut StoreData| &mut data.limits);

		// Install a wall-clock epoch deadline derived from the existing
		// configured execution budget. `epoch_interruption` is enabled on the
		// engine and the ticker in `new()` advances the epoch, so a guest that
		// runs past this budget traps - including one blocked in a host import.
		//
		// `max_execution_time_ms == 0` means "no wall-clock bound". Wasmtime
		// traps immediately at an epoch deadline of 0 ("By default a store
		// will trap immediately with an epoch deadline of 0", Store::
		// set_epoch_deadline), so a disabled budget installs `u64::MAX` ticks
		// instead of trapping every guest on its first epoch check.
		let deadline_ms = self.config.max_execution_time_ms;

		let ticks = if deadline_ms == 0 {
			dev_log!(
				"wasm",
				"max_execution_time_ms is 0; no wall-clock execution bound"
			);

			u64::MAX
		} else {
			// Ceiling division so any non-zero budget gets at least one tick.
			deadline_ms.saturating_add(EpochTickMilliseconds - 1)
				/ EpochTickMilliseconds
		};

		store.set_epoch_deadline(ticks);

		// The activation call is synchronous, so it cannot yield: expiry must
		// terminate with a trap. Log a clear warning at the moment of expiry
		// and return an error, which Wasmtime turns into that trap (no panic,
		// no hang). This is the synchronous-trap behaviour of
		// `epoch_deadline_trap` with an explicit warning attached.
		store.epoch_deadline_callback(|_ctx| {
			dev_log!(
				"wasm",
				"warn: WASM epoch deadline exceeded (wall-clock execution \
				 budget exhausted); trapping guest"
			);

			Err(wasmtime::Error::msg(
				"WASM epoch deadline exceeded: wall-clock execution budget \
				 exhausted",
			))
		});

		dev_log!(
			"wasm",
			"store limits installed: {}MiB memory ceiling (limiter active), \
			 {} instances, {} memories, {} tables, {} table elements, epoch \
			 deadline {} ticks (~{}ms), fuel metering {}",
			self.limits.max_memory_mb,
			self.limits.max_instances,
			self.limits.max_memories,
			self.limits.max_tables,
			self.limits.max_table_size,
			ticks,
			deadline_ms,
			self.config.enable_fuel_metering
		);

		// Set fuel limit if enabled (kept alongside the epoch deadline).
		if self.config.enable_fuel_metering {
			// Set fuel based on execution time (rough approximation: 1 unit =
			// 1000 ns). `0` ms means "no execution budget": fuel consumption
			// is still instrumented engine-wide, and a store with no fuel set
			// starts at 0 and traps on its first instruction, so the unlimited
			// case installs the maximum allowance instead. A budget too large
			// to express in fuel saturates rather than wrapping to a tiny one.
			let fuel = if self.config.max_execution_time_ms == 0 {
				dev_log!(
					"wasm",
					"max_execution_time_ms is 0; fuel metering left unlimited"
				);

				u64::MAX
			} else {
				G!(Take_Some_Or(
					self.config.max_execution_time_ms.checked_mul(1_000),
					fuel,
					{
						dev_log!(
							"wasm",
							"warn: max_execution_time_ms {} overflows the \
							 fuel conversion; saturating at u64::MAX",
							self.config.max_execution_time_ms
						);

						u64::MAX
					}
				))
			};

			store.set_fuel(fuel).map_err(|e| {
				anyhow::anyhow!("Failed to set fuel limit: {}", e)
			})?;
		}

		Ok(store)
	}
}
