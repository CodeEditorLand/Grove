//! # Transport::WASMTransport: direct WASM module communication
//!
//! ## What this is
//!
//! The `TransportStrategy` implementation that talks directly to WebAssembly
//! instances through the WASM runtime, host bridge and memory manager, with an
//! atomic connection flag and per-instance stats.
//!
//! ## What it refuses
//!
//! - Nothing at this level: connect and send failures return the strategy's
//!   error; the runtime owns memory and execution limits.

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
use bbtree::BBTreeMap;
use bytes::Bytes;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	Transport::{
		Strategy::{TransportStats, TransportStrategy, TransportType},
		TransportConfig,
	},
	WASM::{
		HostBridge::HostBridgeImpl,
		MemoryManager::{MemoryLimits, MemoryManagerImpl},
		Runtime::{WASMConfig, WASMRuntime},
		WASMStats,
	},
	dev_log,
};

/// WASM transport for direct module communication
#[derive(Clone, Debug)]
pub struct WASMTransportImpl {
	/// WASM runtime
	runtime:Arc<WASMRuntime>,

	/// Memory manager
	memory_manager:Arc<RwLock<MemoryManagerImpl>>,

	/// Host bridge for communication
	bridge:Arc<HostBridgeImpl>,

	/// Loaded modules
	modules:Arc<BBTreeMap<String, WASMModuleInfo>>,

	/// Transport configuration
	config:TransportConfig,

	/// Connection state
	///
	/// A plain flag, not a `RwLock`: `TransportStrategy::is_connected` is a
	/// synchronous trait method, so a lock here could only be read by blocking
	/// on it - which panics when the caller is a runtime thread (`send` and
	/// `send_no_response` are async). An atomic removes the lock, the panic,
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
	pub fn record_call(&mut self, time_us:u64) {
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
	pub fn record_error(&mut self) { self.error_count += 1; }
}

impl Default for FunctionCallStats {
	fn default() -> Self {
		Self { call_count:0, total_time_us:0, last_call_at:None, error_count:0 }
	}
}

impl WASMTransportImpl {
	/// Create a new WASM transport with default configuration
	pub async fn new(
		enable_wasi:bool,

		memory_limit_mb:u64,

		max_execution_time_ms:u64,
	) -> anyhow::Result<Self> {
		Self::with_config(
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
	pub async fn with_config(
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

		let memory_limits = MemoryLimits::new(
			wasm_config.memory_limit_mb,
			(wasm_config.memory_limit_mb as f64 * 0.75) as u64,
			100,
		);

		let memory_manager =
			Arc::new(RwLock::new(MemoryManagerImpl::new(memory_limits)));

		let bridge = Arc::new(HostBridgeImpl::new());

		Ok(Self {
			runtime,
			memory_manager,
			bridge,
			modules:Arc::new(BBTreeMap::new()),
			config:transport_config,
			connected:Arc::new(AtomicBool::new(true)), /* WASM transport is
			                                            * always "connected"
			                                            * locally */
			stats:Arc::new(RwLock::new(TransportStats::default())),
		})
	}

	/// Get a reference to the WASM runtime
	pub fn runtime(&self) -> &Arc<WASMRuntime> { &self.runtime }

	/// Get a reference to the memory manager
	pub fn memory_manager(&self) -> &Arc<RwLock<MemoryManagerImpl>> {
		&self.memory_manager
	}

	/// Get a reference to the host bridge
	pub fn bridge(&self) -> &Arc<HostBridgeImpl> { &self.bridge }

	/// Get all loaded modules
	pub async fn get_modules(&self) -> HashMap<String, WASMModuleInfo> {
		self.modules.range_cloned::<String, _>(..).collect()
	}

	/// Get WASM runtime statistics
	pub async fn get_wasm_stats(&self) -> WASMStats {
		let memory_manager = self.memory_manager.read().await;

		let mut ModuleCount = 0usize;

		let _ = self.modules.scan::<String, ()>(.., |_, _| {
			ModuleCount += 1;

			std::ops::ControlFlow::Continue(())
		});

		WASMStats {
			modules_loaded:ModuleCount,

			active_instances:ModuleCount, /* In real implementation, track
			                               * instances */

			total_memory_mb:memory_manager.current_usage_mb() as u64,

			total_execution_time_ms:0, // Track from actual calls

			function_calls:self.stats.read().await.messages_sent,
		}
	}

	/// Call a function in a WASM module
	pub async fn call_wasm_function(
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

		if !self.modules.contains_key(module_id) {
			return Err(anyhow::anyhow!("Module not found: {}", module_id));
		}

		// In a real implementation, this would call the actual WASM function
		// For now, we return a mock response
		let response = Bytes::new();

		// Update statistics
		self.modules.update(module_id, |_, module| {
			let stats = module
				.function_stats
				.entry(function_name.to_string())
				.or_default();

			stats.record_call(start.elapsed().as_micros() as u64);
		});

		// Update transport statistics
		let mut stats = self.stats.write().await;

		stats.record_sent(
			args.iter().map(|b| b.len() as u64).sum(),
			start.elapsed().as_micros() as u64,
		);

		stats.record_received(response.len() as u64);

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

		if !self.is_connected() {
			return Err(WASMTransportError::NotConnected);
		}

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

		let module_id = parts[0];

		let function_name = parts[1];

		let args_base64 = parts[2];

		// Decode arguments from base64
		use base64::engine::general_purpose::STANDARD;

		let args =
			vec![Bytes::from(STANDARD.decode(args_base64).map_err(|e| {
				WASMTransportError::InvalidRequest(e.to_string())
			})?)];

		// Call the WASM function
		let response = self
			.call_wasm_function(module_id, function_name, args)
			.await
			.map_err(|e| {
				WASMTransportError::FunctionCallFailed(e.to_string())
			})?;

		// Convert response to Vec<u8>
		let response_vec = response.to_vec();

		let latency_us = start.elapsed().as_micros() as u64;

		dev_log!(
			"transport",
			"WASM transport request completed in {}µs",
			latency_us
		);

		Ok(response_vec)
	}

	async fn send_no_response(&self, data:&[u8]) -> Result<(), Self::Error> {
		if !self.is_connected() {
			return Err(WASMTransportError::NotConnected);
		}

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

	/// Sync by trait contract (`TransportStrategy::is_connected`), so it must
	/// not touch a `tokio::sync` lock: reading one by blocking panics on a
	/// runtime thread, and both call sites (`send`, `send_no_response`) are
	/// async. A relaxed atomic load is correct here - the flag carries no
	/// invariant beyond itself.
	fn is_connected(&self) -> bool { self.connected.load(Ordering::Relaxed) }

	fn transport_type(&self) -> TransportType { TransportType::WASM }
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

	#[tokio::test]
	async fn test_wasm_transport_creation() {
		let result = WASMTransportImpl::new(true, 512, 30000).await;

		assert!(result.is_ok());

		let transport = result.unwrap();

		// WASM transport should always be connected
		assert!(transport.is_connected());
	}

	#[test]
	fn test_function_call_stats() {
		let mut stats = FunctionCallStats::default();

		stats.record_call(100);

		assert_eq!(stats.call_count, 1);

		assert_eq!(stats.total_time_us, 100);

		assert!(stats.last_call_at.is_some());
	}

	#[tokio::test]
	async fn test_wasm_transport_not_connected_after_close() {
		let transport = WASMTransportImpl::new(true, 512, 30000).await.unwrap();

		let _:anyhow::Result<()> =
			transport.close().await.map_err(|e| anyhow::anyhow!(e.to_string()));

		assert!(!transport.is_connected());
	}

	#[tokio::test]
	async fn test_get_wasm_stats() {
		let transport = WASMTransportImpl::new(true, 512, 30000).await.unwrap();

		let stats = transport.get_wasm_stats().await;

		assert_eq!(stats.modules_loaded, 0);

		assert_eq!(stats.active_instances, 0);
	}
}
