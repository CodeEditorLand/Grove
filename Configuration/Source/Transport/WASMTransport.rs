//! # Transport::WASMTransport: direct WASM module communication
//!
//! ## Contract
//!
//! - `WASMTransportImpl::new(enable_wasi, memory_limit_mb,
//!   max_execution_time_ms) -> Result<Self>` and `WithConfig(wasm_config,
//!   transport_config) -> Result<Self>`: async; build a WASM runtime, memory
//!   manager and host bridge and start connected.
//! - `TransportStrategy` implementation: `connect` sets the flag; `close`
//!   clears it; `send` parses `module_id:function_name:base64_args` and calls
//!   `CallWASMFunction`; `SendNoResponse` delegates to `send`.
//! - `LoadModule(module_id, wasm_bytes) -> Result<()>`: compiles the bytes with
//!   the runtime, instantiates the module in a fresh store with the runtime's
//!   linker (WASI preview1 when enabled) and records the instance and its
//!   metadata; refuses duplicate module ids.
//! - `CallWASMFunction(module_id, function_name, args) -> Result<Bytes>`:
//!   refuses an unknown module (`G!(Guard(...))`) or an unknown export,
//!   marshals `args` through `HostBridge::MarshalArgsWithGuest` against the
//!   instance's `memory`/`__grove_alloc` exports (so strings and structured
//!   values become length-prefixed guest pointers), calls the export through
//!   Wasmtime and unmarshals the first result through
//!   `HostBridge::UnmarshalReturn`; records call and transport statistics.
//! - `IsConnected()` is a relaxed `AtomicBool` load, never a lock.
//! - `send` refuses a disconnected transport (`NotConnected`), invalid UTF-8,
//!   fewer than three colon-separated fields or invalid base64
//!   (`InvalidRequest`), and a call failure (`FunctionCallFailed`) (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - `GetWASMStats` reports the module count as both loaded modules and active
//!   instances, maps `messages_sent` to `function_calls`, and reports zero
//!   execution time.
//! - Only the first result of a multi-value export is unmarshalled; a void
//!   export returns empty `Bytes`.
//! - String/structured arguments require the guest to export `memory` and
//!   `__grove_alloc`; numeric arguments need neither.

use std::{
	collections::HashMap,
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
};

use async_trait::async_trait;
use base64::Engine;
use bbtree::unsync::BBTreeMap;
use bytes::Bytes;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	Transport::{
		Strategy::{TransportStats, TransportStrategy, TransportType},
		TransportConfig,
	},
	WASM::{
		GuestMemory::StoreInstance,
		HostBridge::{HostBridgeImpl, MarshalArgsWithGuest, UnmarshalReturn},
		MemoryManager::{MemoryLimits, MemoryManagerImpl},
		Runtime::{StoreData, WASMConfig, WASMRuntime},
		WASMStats,
	},
	dev_log,
};

/// One instantiated WASM module: the store that owns it and the instance.
pub struct ModuleInstance {
	/// Store holding the instance's memory, limits and WASI context.
	pub store:wasmtime::Store<StoreData>,

	/// The instantiated module.
	pub instance:wasmtime::Instance,
}

impl std::fmt::Debug for ModuleInstance {
	fn fmt(&self, f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.debug_struct("ModuleInstance").finish_non_exhaustive()
	}
}

/// WASM transport for direct module communication
#[derive(Clone, Debug)]
pub struct WASMTransportImpl {
	/// WASM runtime
	runtime:Arc<WASMRuntime>,

	/// Memory manager
	memory_manager:Arc<RwLock<MemoryManagerImpl>>,

	/// Host bridge for communication
	bridge:Arc<HostBridgeImpl>,

	/// Loaded modules, keyed by module id.
	modules:Arc<std::sync::Mutex<BBTreeMap<String, WASMModuleInfo>>>,

	/// Instantiated modules, keyed by module id.
	instances:Arc<std::sync::Mutex<BBTreeMap<String, ModuleInstance>>>,

	/// Transport configuration
	config:TransportConfig,

	/// Connection state
	///
	/// A plain flag, not a `RwLock`: `TransportStrategy::IsConnected` is a
	/// synchronous trait method, so a lock here could only be read by blocking
	/// on it - which panics when the caller is a runtime thread (`send` and
	/// `SendNoResponse` are async). An atomic removes the lock, the panic,
	/// and the false `NotConnected` that a non-blocking `try_read` would
	/// report under contention.
	connected:Arc<AtomicBool>,

	/// Transport statistics
	stats:Arc<RwLock<TransportStats>>,
}

/// Information about a loaded WASM module
#[derive(Debug, Clone)]
pub struct WASMModuleInfo {
	/// Module ID
	pub id:String,

	/// Module name (if available)
	pub name:Option<String>,

	/// Path to module file
	pub path:Option<PathBuf>,

	/// Module loaded timestamp
	pub loaded_at:u64,

	/// Function statistics
	pub function_stats:HashMap<String, FunctionCallStats>,
}

/// Statistics for function calls
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionCallStats {
	/// Number of calls
	pub call_count:u64,

	/// Total execution time in microseconds
	pub total_time_us:u64,

	/// Last call timestamp
	pub last_call_at:Option<u64>,

	/// Number of errors
	pub error_count:u64,
}

impl FunctionCallStats {
	/// Record a successful function call
	pub fn RecordCall(&mut self, time_us:u64) {
		self.call_count += 1;

		self.total_time_us += time_us;

		self.last_call_at = Some(
			std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_secs())
				.unwrap_or(0),
		);
	}

	/// Record a failed function call
	pub fn RecordError(&mut self) { self.error_count += 1; }
}

impl Default for FunctionCallStats {
	fn default() -> Self {
		Self { call_count:0, error_count:0, last_call_at:None, total_time_us:0 }
	}
}

impl WASMTransportImpl {
	/// Creates a WASM transport with the given WASI flag, memory limit and
	/// execution-time budget, using the default transport configuration.
	///
	/// # Errors
	///
	/// Returns an error when the WASM runtime cannot be created.
	pub async fn new(
		enable_wasi:bool,

		memory_limit_mb:u64,

		max_execution_time_ms:u64,
	) -> anyhow::Result<Self> {
		Self::WithConfig(
			WASMConfig::new(
				memory_limit_mb,
				max_execution_time_ms,
				enable_wasi,
			),
			TransportConfig::default(),
		)
		.await
	}

	/// Create a new WASM transport with custom configuration
	///
	/// Async because the runtime must be built on the *ambient* reactor. The
	/// previous version created a private tokio runtime and blocked on
	/// `WASMRuntime::new` inside it, which (a) panicked when called from a
	/// runtime context ("Cannot block the current thread from within a
	/// runtime") and (b) spawned the epoch ticker on that temporary runtime,
	/// which was dropped at the end of the statement - killing the ticker, so
	/// the per-store epoch deadline never advanced and the wall-clock bound
	/// silently degraded to fuel-only.
	///
	/// # Errors
	///
	/// Returns an error when the WASM runtime cannot be created.
	pub async fn WithConfig(
		wasm_config:WASMConfig,

		transport_config:TransportConfig,
	) -> anyhow::Result<Self> {
		// `WASMRuntime::new` spawns its epoch ticker via
		// `Handle::try_current()`, so awaiting it here puts the ticker on the
		// caller's reactor, whose lifetime outlives this constructor.
		let runtime =
			Arc::new(WASMRuntime::new(wasm_config.clone()).await.map_err(
				|e| anyhow::anyhow!("Failed to create WASM runtime: {}", e),
			)?);

		let memory_manager =
			Arc::new(RwLock::new(MemoryManagerImpl::new(MemoryLimits::new(
				wasm_config.memory_limit_mb,
				(wasm_config.memory_limit_mb as f64 * 0.75) as u64,
				100,
			))));

		Ok(Self {
			bridge:Arc::new(HostBridgeImpl::new()),
			config:transport_config,
			connected:Arc::new(AtomicBool::new(true)),
			instances:Arc::new(std::sync::Mutex::new(BBTreeMap::new())),
			memory_manager,
			modules:Arc::new(std::sync::Mutex::new(BBTreeMap::new())),
			runtime, /* WASM transport is
			          * always "connected"
			          * locally */
			stats:Arc::new(RwLock::new(TransportStats::default())),
		})
	}

	/// Get a reference to the WASM runtime
	pub fn runtime(&self) -> &Arc<WASMRuntime> { &self.runtime }

	/// Get a reference to the memory manager
	pub fn MemoryManager(&self) -> &Arc<RwLock<MemoryManagerImpl>> {
		&self.memory_manager
	}

	/// Get a reference to the host bridge
	pub fn bridge(&self) -> &Arc<HostBridgeImpl> { &self.bridge }

	/// Get all loaded modules
	pub async fn GetModules(&self) -> HashMap<String, WASMModuleInfo> {
		self.modules
			.lock()
			.map(|Modules| {
				Modules.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
			})
			.unwrap_or_default()
	}

	/// Get WASM runtime statistics
	pub async fn GetWASMStats(&self) -> WASMStats {
		let memory_manager = self.memory_manager.read().await;

		let ModuleCount =
			self.modules.lock().map(|Modules| Modules.len()).unwrap_or(0);

		WASMStats {
			active_instances:ModuleCount,

			function_calls:self.stats.read().await.messages_sent, /* approximation:
			                                                       * sent messages stand in
			                                                       * for calls */

			modules_loaded:ModuleCount,

			total_execution_time_ms:0, // not tracked; always 0

			total_memory_mb:memory_manager.CurrentUsageMB() as u64,
		}
	}

	/// Load a WASM module: compile it, instantiate it in a fresh store and
	/// record its metadata.
	///
	/// # Errors
	///
	/// Returns an error when the module id is already loaded, the bytes do not
	/// compile, or instantiation fails.
	pub async fn LoadModule(
		&self,

		module_id:&str,

		wasm_bytes:&[u8],
	) -> anyhow::Result<()> {
		if self
			.modules
			.lock()
			.map(|Modules| Modules.contains_key(module_id))
			.unwrap_or(false)
		{
			return Err(anyhow::anyhow!(
				"Module already loaded: {}",
				module_id
			));
		}

		let Module = self.runtime.CompileModule(wasm_bytes)?;

		let mut Store = self.runtime.CreateStore()?;

		let Linker = self.runtime.CreateLinker(false)?;

		let Instance =
			Linker.instantiate(&mut Store, &Module).map_err(|e| {
				anyhow::anyhow!(
					"Failed to instantiate module {}: {}",
					module_id,
					e
				)
			})?;

		let loaded_at = std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|d| d.as_secs())
			.unwrap_or(0);

		if let Ok(mut Modules) = self.modules.lock() {
			let _ = Modules.insert(
				module_id.to_string(),
				WASMModuleInfo {
					function_stats:HashMap::new(),
					id:module_id.to_string(),
					loaded_at,
					name:Some(module_id.to_string()),
					path:None,
				},
			);
		}

		if let Ok(mut Instances) = self.instances.lock() {
			let _ = Instances.insert(
				module_id.to_string(),
				ModuleInstance { instance:Instance, store:Store },
			);
		}

		Ok(())
	}

	/// Call a function in a WASM module
	pub async fn CallWASMFunction(
		&self,

		module_id:&str,

		function_name:&str,

		args:Vec<Bytes>,
	) -> anyhow::Result<Bytes> {
		let start = std::time::Instant::now();

		dev_log!(
			"wasm",
			"Calling WASM function: {}::{} with {} arguments",
			module_id,
			function_name,
			args.len()
		);

		let Known = self
			.modules
			.lock()
			.map(|Modules| Modules.contains_key(module_id))
			.unwrap_or(false);

		G!(Guard(Known, anyhow::anyhow!("Module not found: {}", module_id)));

		let response = {
			let mut Instances = self.instances.lock().map_err(|_| {
				anyhow::anyhow!("Module instances lock poisoned")
			})?;

			let ModuleInstance { store, instance } =
				Instances.get_mut(module_id).ok_or_else(|| {
					anyhow::anyhow!("Module not instantiated: {}", module_id)
				})?;

			let Function = instance
				.get_func(&mut *store, function_name)
				.ok_or_else(|| {
					anyhow::anyhow!(
						"Function not found: {}::{}",
						module_id,
						function_name
					)
				})?;

			let WASMArgs = {
				let mut Context = StoreInstance::new(&mut *store, &*instance);

				MarshalArgsWithGuest(args.clone(), &mut Context)?
			};

			let mut Results = vec![
				wasmtime::Val::I32(0);
				Function.ty(&*store).results().len()
			];

			Function.call(&mut *store, &WASMArgs, &mut Results).map_err(
				|e| {
					anyhow::anyhow!(
						"WASM call failed: {}::{}: {}",
						module_id,
						function_name,
						e
					)
				},
			)?;

			match Results.into_iter().next() {
				Some(Value) => UnmarshalReturn(Value)?,

				None => Bytes::new(),
			}
		};

		// Update statistics
		if let Ok(mut Modules) = self.modules.lock() {
			if let Some(module) = Modules.get_mut(module_id) {
				module
					.function_stats
					.entry(function_name.to_string())
					.or_default()
					.RecordCall(start.elapsed().as_micros() as u64);
			}
		}

		// Update transport statistics
		let mut stats = self.stats.write().await;

		stats.RecordSent(
			args.iter().map(|b| b.len() as u64).sum(),
			start.elapsed().as_micros() as u64,
		);

		stats.RecordReceived(response.len() as u64);

		Ok(response)
	}
}

#[async_trait]
impl TransportStrategy for WASMTransportImpl {
	type Error = WASMTransportError;

	async fn connect(&self) -> Result<(), Self::Error> {
		dev_log!("transport", "WASM transport connecting");

		// WASM transport is always "connected" locally
		self.connected.store(true, Ordering::Relaxed);

		dev_log!("transport", "WASM transport connected");

		Ok(())
	}

	async fn send(&self, request:&[u8]) -> Result<Vec<u8>, Self::Error> {
		let start = std::time::Instant::now();

		G!(Guard(self.IsConnected(), WASMTransportError::NotConnected));

		dev_log!(
			"transport",
			"Sending WASM transport request ({} bytes)",
			request.len()
		);

		// Parse request - it should contain module ID and function name
		// For simplicity, we use a minimal format:
		// module_id:function_name:base64_args
		let request_str = std::str::from_utf8(request)
			.map_err(|e| WASMTransportError::InvalidRequest(e.to_string()))?;

		let parts:Vec<&str> = request_str.splitn(3, ':').collect();

		if parts.len() < 3 {
			return Err(WASMTransportError::InvalidRequest(
				"Invalid request format".to_string(),
			));
		}

		// Decode arguments from base64
		use base64::engine::general_purpose::STANDARD;

		let args =
			vec![Bytes::from(STANDARD.decode(parts[2]).map_err(|e| {
				WASMTransportError::InvalidRequest(e.to_string())
			})?)];

		// Call the WASM function
		let response =
			self.CallWASMFunction(parts[0], parts[1], args).await.map_err(
				|e| WASMTransportError::FunctionCallFailed(e.to_string()),
			)?;

		// Convert response to Vec<u8>
		let response_vec = response.to_vec();

		dev_log!(
			"transport",
			"WASM transport request completed in {}µs",
			(start.elapsed().as_micros() as u64)
		);

		Ok(response_vec)
	}

	async fn SendNoResponse(&self, data:&[u8]) -> Result<(), Self::Error> {
		G!(Guard(self.IsConnected(), WASMTransportError::NotConnected));

		dev_log!(
			"transport",
			"Sending WASM transport request without response ({} bytes)",
			data.len()
		);

		// For fire-and-forget calls, we still execute but ignore the response
		self.send(data).await?;

		Ok(())
	}

	async fn close(&self) -> Result<(), Self::Error> {
		dev_log!("transport", "Closing WASM transport");

		self.connected.store(false, Ordering::Relaxed);

		dev_log!("transport", "WASM transport closed");

		Ok(())
	}

	/// Sync by trait contract (`TransportStrategy::IsConnected`), so it must
	/// not touch a `tokio::sync` lock: reading one by blocking panics on a
	/// runtime thread, and both call sites (`send`, `SendNoResponse`) are
	/// async. A relaxed atomic load is correct here - the flag carries no
	/// invariant beyond itself.
	fn IsConnected(&self) -> bool { self.connected.load(Ordering::Relaxed) }

	fn TransportType(&self) -> TransportType { TransportType::WASM }
}

/// WASM transport errors
#[derive(Debug, thiserror::Error)]
pub enum WASMTransportError {
	/// Module not found error
	#[error("Module not found: {0}")]
	ModuleNotFound(String),

	/// Function not found error
	#[error("Function not found: {0}")]
	FunctionNotFound(String),

	/// Function call failed error
	#[error("Function call failed: {0}")]
	FunctionCallFailed(String),

	/// Memory error
	#[error("Memory error: {0}")]
	MemoryError(String),

	/// Runtime error
	#[error("Runtime error: {0}")]
	RuntimeError(String),

	/// Invalid request error
	#[error("Invalid request: {0}")]
	InvalidRequest(String),

	/// Not connected error
	#[error("Not connected")]
	NotConnected,

	/// Compilation failed error
	#[error("Compilation failed: {0}")]
	CompilationFailed(String),

	/// Timeout error
	#[error("Timeout")]
	Timeout,
}

#[cfg(test)]
mod Test {
	use super::*;
	use crate::Transport::Strategy::TransportStrategy;

	/// Asserts a new transport starts connected.
	#[tokio::test]
	async fn test_wasm_transport_creation() {
		let result = WASMTransportImpl::new(true, 512, 30000).await;

		assert!(result.is_ok());

		// WASM transport should always be connected
		assert!(result.unwrap().IsConnected());
	}

	/// Asserts `RecordCall` increments the count and records the time and
	/// timestamp.
	#[test]
	fn test_function_call_stats() {
		let mut stats = FunctionCallStats::default();

		stats.RecordCall(100);

		assert_eq!(stats.call_count, 1);

		assert_eq!(stats.total_time_us, 100);

		assert!(stats.last_call_at.is_some());
	}

	/// Asserts `close` clears the connected flag.
	#[tokio::test]
	async fn test_wasm_transport_not_connected_after_close() {
		let transport = WASMTransportImpl::new(true, 512, 30000).await.unwrap();

		let _:anyhow::Result<()> =
			transport.close().await.map_err(|e| anyhow::anyhow!(e.to_string()));

		assert!(!transport.IsConnected());
	}

	/// Asserts a fresh transport reports no loaded modules or instances.
	#[tokio::test]
	async fn test_get_wasm_stats() {
		let transport = WASMTransportImpl::new(true, 512, 30000).await.unwrap();

		let stats = transport.GetWASMStats().await;

		assert_eq!(stats.modules_loaded, 0);

		assert_eq!(stats.active_instances, 0);
	}

	/// The WASM binary for
	/// `(module (func (export "add") (param i32 i32) (result i32) local.get 0
	/// local.get 1 i32.add))`.
	const AddModule:[u8; 41] = [
		0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00, // magic + version
		0x01, 0x07, 0x01, 0x60, 0x02, 0x7F, 0x7F, 0x01,
		0x7F, // (i32,i32)->i32
		0x03, 0x02, 0x01, 0x00, // function section
		0x07, 0x07, 0x01, 0x03, 0x61, 0x64, 0x64, 0x00,
		0x00, // export add
		0x0A, 0x09, 0x01, 0x07, 0x00, 0x20, 0x00, 0x20, 0x01, 0x6A,
		0x0B, // code
	];

	/// Asserts a loaded module's export runs through Wasmtime and its result is
	/// unmarshalled back to JSON bytes.
	#[tokio::test]
	async fn test_call_wasm_function_invokes_export() {
		let transport = WASMTransportImpl::new(true, 512, 30000).await.unwrap();

		transport.LoadModule("adder", &AddModule).await.unwrap();

		assert_eq!(
			std::str::from_utf8(
				&transport
					.CallWASMFunction(
						"adder",
						"add",
						vec![
							Bytes::from_static(b"2"),
							Bytes::from_static(b"3")
						],
					)
					.await
					.unwrap()
			)
			.unwrap(),
			"5"
		);
	}

	/// Asserts an unknown export is refused by name.
	#[tokio::test]
	async fn test_call_wasm_function_refuses_unknown_export() {
		let transport = WASMTransportImpl::new(true, 512, 30000).await.unwrap();

		transport.LoadModule("adder", &AddModule).await.unwrap();

		let result = transport.CallWASMFunction("adder", "sub", vec![]).await;

		assert!(result.is_err());

		assert!(result.unwrap_err().to_string().contains("Function not found"));
	}
}
