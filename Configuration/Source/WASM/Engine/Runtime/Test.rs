//! # WASM::Engine::Runtime::Test: runtime tests
//!
//! ## Contract
//!
//! - Covers runtime creation, default config, store creation, sandbox limits,
//!   execution-time and fuel conversion (exact units, proportionality,
//!   saturation and the fuel installed in a created store), instance
//!   registration, module validation, shutdown and WASI capability grants.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here compiles a real multi-section module.
//! - Fuel is checked as an allowance in wasmtime fuel units; no test here
//!   executes a fuel-burning guest loop.

#[cfg(test)]
mod Test {
	/// Asserts a runtime can be created with the default configuration.
	#[tokio::test]
	async fn test_wasm_runtime_creation() {
		assert!(WASMRuntime::new(WASMConfig::default()).await.is_ok());
	}

	/// Asserts the default config enables WASI and sets a 512 MB memory limit.
	#[tokio::test]
	async fn test_wasm_config_default() {
		let config = WASMConfig::default();

		assert!(config.enable_wasi);

		assert_eq!(config.memory_limit_mb, 512);
	}

	/// Asserts a store can be created from the default runtime.
	#[tokio::test]
	async fn test_create_store() {
		assert!(
			WASMRuntime::new(WASMConfig::default())
				.await
				.unwrap()
				.CreateStore()
				.is_ok()
		);
	}

	/// A valid module with no sections at all: instantiates with no imports
	/// and defines no memories or tables.
	const EmptyModule:&[u8] = &[
		0x00, 0x61, 0x73, 0x6D, // Magic number

		0x01, 0x00, 0x00, 0x00, // Version 1
	];

	/// `(module (table 1 funcref))`: one table section declaring a single
	/// funcref table with minimum size 1 and no maximum.
	const OneTableModule:&[u8] = &[
		// header: magic number + version 1
		0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00,

		// table section (id 4): 1 table, funcref, min 1, no max
		0x04, 0x04, 0x01, 0x70, 0x00, 0x01,
	];

	/// `(module (table 8 funcref))`: one table whose minimum size is 8.
	const TableOf8Module:&[u8] = &[
		// header: magic number + version 1
		0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00,

		// table section (id 4): 1 table, funcref, min 8, no max
		0x04, 0x04, 0x01, 0x70, 0x00, 0x08,
	];

	/// The default limits with the named ceilings overridden.
	fn SandboxLimits(
		max_instances:usize,

		max_tables:usize,

		max_table_size:u32,
	) -> MemoryLimits {
		MemoryLimits {
			max_instances,

			max_table_size,

			max_tables,
			..MemoryLimits::default()
		}
	}

	/// Asserts a configured `max_instances` of 2 refuses the third
	/// instantiation.
	#[tokio::test]
	async fn test_configured_max_instances_is_enforced() {
		// `max_instances = 2` must refuse the third instantiation.
		let runtime = WASMRuntime::NewWithLimits(
			WASMConfig::default(),

			SandboxLimits(2, 10, 1024),
		)
		.await
		.unwrap();

		assert_eq!(runtime.limits().max_instances, 2);

		let module = Module::new(runtime.engine(), EmptyModule).unwrap();

		let mut store = runtime.CreateStore().unwrap();

		assert!(Instance::new(&mut store, &module, &[]).is_ok());

		assert!(Instance::new(&mut store, &module, &[]).is_ok());

		assert!(
			Instance::new(&mut store, &module, &[]).is_err(),

			"the third instantiation must be refused by the configured limit \
			 of 2"
		);
	}

	/// Asserts the default instance limit allows three instantiations.
	#[tokio::test]
	async fn test_default_max_instances_allows_third_instance() {
		// The same three instantiations under the default limit (100) succeed,
		// so the refusal above is the configured value and not an
		// engine-wide cap.
		let runtime = WASMRuntime::new(WASMConfig::default()).await.unwrap();

		assert_eq!(runtime.limits().max_instances, 100);

		let module = Module::new(runtime.engine(), EmptyModule).unwrap();

		let mut store = runtime.CreateStore().unwrap();

		for _ in 0..3 {
			assert!(Instance::new(&mut store, &module, &[]).is_ok());
		}
	}

	/// Asserts `max_tables = 1` refuses a second table while the default 10
	/// admits two.
	#[tokio::test]
	async fn test_configured_max_tables_is_enforced() {
		// One module-defined table per instantiation: `max_tables = 1` admits
		// one table and refuses the second, while the default of 10 admits
		// both.
		let module_bytes = OneTableModule;

		let tight = WASMRuntime::NewWithLimits(
			WASMConfig::default(),

			SandboxLimits(10, 1, 1024),
		)
		.await
		.unwrap();

		let module = Module::new(tight.engine(), module_bytes).unwrap();

		let mut store = tight.CreateStore().unwrap();

		assert!(Instance::new(&mut store, &module, &[]).is_ok());

		assert!(
			Instance::new(&mut store, &module, &[]).is_err(),

			"the second table must be refused by the configured limit of 1"
		);

		let loose = WASMRuntime::new(WASMConfig::default()).await.unwrap();

		assert_eq!(loose.limits().max_tables, 10);

		let module = Module::new(loose.engine(), module_bytes).unwrap();

		let mut store = loose.CreateStore().unwrap();

		assert!(Instance::new(&mut store, &module, &[]).is_ok());

		assert!(Instance::new(&mut store, &module, &[]).is_ok());
	}

	/// Asserts `max_table_size = 4` refuses a module whose table starts at 8
	/// elements.
	#[tokio::test]
	async fn test_configured_max_table_size_is_enforced() {
		// `max_table_size = 4` refuses a module whose table starts at 8
		// elements.
		let runtime = WASMRuntime::NewWithLimits(
			WASMConfig::default(),

			SandboxLimits(10, 10, 4),
		)
		.await
		.unwrap();

		let module = Module::new(runtime.engine(), TableOf8Module).unwrap();

		let mut store = runtime.CreateStore().unwrap();

		assert!(
			Instance::new(&mut store, &module, &[]).is_err(),

			"a table of 8 elements must be refused by the configured limit of \
			 4"
		);
	}

	/// Asserts a zero execution budget installs maximum fuel and lets a guest
	/// instantiate.
	#[tokio::test]
	async fn test_zero_execution_time_means_no_limit() {
		// `max_execution_time_ms = 0` disables the execution budget: fuel is
		// set to the maximum allowance (not 0, which traps on the first
		// instruction) and the epoch deadline is not zero (which Wasmtime
		// traps on immediately), so a guest runs instead of trapping at once.
		let config =
			WASMConfig { max_execution_time_ms:0, ..WASMConfig::default() };

		let runtime = WASMRuntime::new(config).await.unwrap();

		let mut store = runtime.CreateStore().unwrap();

		assert_eq!(
			store.get_fuel().unwrap(),

			u64::MAX,

			"a disabled budget must install the maximum fuel allowance"
		);

		assert!(
			Instance::new(
				&mut store,

				&Module::new(runtime.engine(), EmptyModule).unwrap(),

				&[]
			)
			.is_ok()
		);
	}

	/// Asserts an overflowing millisecond budget saturates fuel to `u64::MAX`.
	#[tokio::test]
	async fn test_fuel_conversion_saturates_on_overflow() {
		// `ms * 1000` cannot be expressed for u64::MAX; the conversion must
		// saturate rather than wrap to a tiny allowance.
		let config = WASMConfig {
			max_execution_time_ms:u64::MAX,
			..WASMConfig::default()
		};

		assert_eq!(
			WASMRuntime::new(config)
				.await
				.unwrap()
				.CreateStore()
				.unwrap()
				.get_fuel()
				.unwrap(),

			u64::MAX
		);
	}

	/// Asserts the fuel allowance is measured in wasmtime fuel units at the
	/// documented policy rate (not nanoseconds): one millisecond grants
	/// `FuelUnitsPerMillisecond` units and the allowance scales linearly.
	#[test]
	fn test_fuel_allowance_uses_documented_instruction_units() {
		// The rate is an upper-bound policy calibration: 10^10 fuel units per
		// second of budget, so a guest sustaining at most that rate reaches
		// the wall-clock epoch deadline first.
		assert_eq!(FuelUnitsPerMillisecond, 10_000_000);

		assert_eq!(
			WASMConfig { max_execution_time_ms:1, ..WASMConfig::default() }
				.FuelAllowance(),

			FuelUnitsPerMillisecond
		);

		assert_eq!(
			WASMConfig { max_execution_time_ms:2, ..WASMConfig::default() }
				.FuelAllowance(),

			2 * FuelUnitsPerMillisecond
		);

		// A zero budget is unlimited, never zero fuel (which traps at once).
		let Unlimited =
			WASMConfig { max_execution_time_ms:0, ..WASMConfig::default() };

		assert_eq!(Unlimited.FuelAllowance(), u64::MAX);
	}

	/// Asserts the fuel allowance saturates at the exact overflow boundary
	/// instead of wrapping, and a created store receives that allowance.
	#[tokio::test]
	async fn test_fuel_allowance_saturates_at_overflow_boundary() {
		let Largest = u64::MAX / FuelUnitsPerMillisecond;

		let AtLimit = WASMConfig {
			max_execution_time_ms:Largest,
			..WASMConfig::default()
		};

		assert_eq!(AtLimit.FuelAllowance(), Largest * FuelUnitsPerMillisecond);

		assert!(AtLimit.FuelAllowance() < u64::MAX);

		assert_eq!(
			WASMConfig {
				max_execution_time_ms:Largest + 1,
				..WASMConfig::default()
			}
			.FuelAllowance(),

			u64::MAX
		);

		assert_eq!(
			WASMRuntime::new(AtLimit)
				.await
				.unwrap()
				.CreateStore()
				.unwrap()
				.get_fuel()
				.unwrap(),

			Largest * FuelUnitsPerMillisecond,

			"the store must install the configured fuel allowance"
		);
	}

	/// Asserts a store created from a small millisecond budget receives the
	/// exact proportional allowance in fuel units.
	#[tokio::test]
	async fn test_store_installs_proportional_fuel_allowance() {
		assert_eq!(
			WASMRuntime::new(WASMConfig {
				max_execution_time_ms:2,
				..WASMConfig::default()
			})
			.await
			.unwrap()
			.CreateStore()
			.unwrap()
			.get_fuel()
			.unwrap(),

			2 * FuelUnitsPerMillisecond
		);
	}

	/// Asserts registering and unregistering an instance updates the count.
	#[tokio::test]
	async fn test_instance_registration() {
		let runtime = WASMRuntime::new(WASMConfig::default()).await.unwrap();

		runtime.RegisterInstance("test-instance".to_string()).await.unwrap();

		assert_eq!(runtime.InstanceCount().await, 1);

		runtime.UnregisterInstance("test-instance").await.unwrap();

		assert_eq!(runtime.InstanceCount().await, 0);
	}

	/// Exercises `ValidateModule` on an empty module without asserting the
	/// result.
	#[tokio::test]
	async fn test_validate_module() {
		let runtime = WASMRuntime::new(WASMConfig::default()).await.unwrap();

		// The 8-byte header is a valid empty module.
		let empty_wasm = vec![
			0x00, 0x61, 0x73, 0x6D, // Magic number

			0x01, 0x00, 0x00, 0x00, // Version 1
		];

		// Result intentionally unchecked; the test only exercises the call.
		let result = runtime.ValidateModule(&empty_wasm);
	}

	/// Asserts `shutdown` releases each registered instance's memory-manager
	/// allocations and empties the instance registry.
	#[tokio::test]
	async fn test_shutdown_releases_instance_allocations() {
		let Runtime = WASMRuntime::new(WASMConfig::default()).await.unwrap();

		Runtime.RegisterInstance("instance-1".to_string()).await.unwrap();

		{
			let Shared = Runtime.MemoryManager();

			let mut Manager = Shared.write().await;

			Manager
				.AllocateMemory("instance-1", "linear", 1024)
				.expect("allocation");
		}

		assert!(Runtime.MemoryManager().read().await.CurrentUsageBytes() > 0);

		Runtime.shutdown().await.unwrap();

		assert_eq!(Runtime.MemoryManager().read().await.CurrentUsageBytes(), 0);

		assert_eq!(Runtime.InstanceCount().await, 0);
	}

	/// WASI capability grants are deny-by-default and each builder method
	/// records exactly its own grant.
	#[test]
	fn test_wasi_capabilities_are_denied_by_default_and_granted_explicitly() {
		let Defaults = WASMConfig::default();

		assert!(Defaults.enable_wasi);

		assert_eq!(Defaults.wasi_capabilities, WasiCapabilities::default());

		assert!(Defaults.wasi_capabilities.preopened_dirs.is_empty());

		assert!(Defaults.wasi_capabilities.env.is_empty());

		assert!(Defaults.wasi_capabilities.args.is_empty());

		assert!(!Defaults.wasi_capabilities.inherit_env);

		assert!(!Defaults.wasi_capabilities.inherit_args);

		assert!(!Defaults.wasi_capabilities.inherit_stdio);

		assert!(!Defaults.wasi_capabilities.allow_network);

		let mut Config = WASMConfig::default();

		Config
			.GrantWasiDir("/host/data", "/guest/data", true)
			.GrantWasiEnv("LAND", "1")
			.GrantWasiArg("--flag")
			.InheritWasiEnv()
			.InheritWasiArgs()
			.InheritWasiStdio()
			.AllowWasiNetwork();

		assert_eq!(
			Config.wasi_capabilities.preopened_dirs,

			vec![WasiPreopenDir {
				guest_path:"/guest/data".to_string(),
				host_path:PathBuf::from("/host/data"),
				read_write:true,
			}]
		);

		assert_eq!(
			Config.wasi_capabilities.env,

			vec![("LAND".to_string(), "1".to_string())]
		);

		assert_eq!(Config.wasi_capabilities.args, vec!["--flag".to_string()]);

		assert!(Config.wasi_capabilities.inherit_env);

		assert!(Config.wasi_capabilities.inherit_args);

		assert!(Config.wasi_capabilities.inherit_stdio);

		assert!(Config.wasi_capabilities.allow_network);
	}

	use std::path::PathBuf;

	use wasmtime::{Instance, Module};

	use crate::WASM::Engine::{
		MemoryManager::Contract::MemoryLimits::ContractMemoryLimits as MemoryLimits,
		Runtime::{
			Contract::{
				FuelUnitsPerMillisecond::Const as FuelUnitsPerMillisecond,
				WASMConfig::WASMConfiguration as WASMConfig,
				WasiCapabilities::ContractWasiCapabilities as WasiCapabilities,
				WasiPreopenDir::WasiPreopenDirectory as WasiPreopenDir,
			},
			EngineRuntime as WASMRuntime,
		},
	};
}
