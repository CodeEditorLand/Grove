//! # WASM: WebAssembly runtime support
//!
//! ## Contract
//!
//! - Declares `EventDispatcher`, `FunctionExport`, `GuestMemory`, `HostBridge`,
//!   `MemoryManager`, `ModuleLoader` and `Runtime`.
//! - `DefaultMemoryLimitMB: u64 = 512`, `DefaultMaxExecutionTimeMilliseconds:
//!   u64 = 30000` and `DefaultTableSize: u32 = 1024`: the default runtime
//!   limits.
//! - `WASMStats`: counts of loaded modules, active instances, total memory,
//!   total execution time and function calls; `Default` starts every field at
//!   zero.
//! - `InitWASMRuntime() -> Result<Runtime::WASMRuntime>`: async; creates a
//!   runtime with `WASMConfig::default()`.
//! - Refuses runtime creation when `WASMRuntime::new` fails (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not load or execute modules itself; the child modules own loading,
//!   memory limits, host bridging and execution.

pub mod FunctionExport;

pub mod EventDispatcher;

pub mod GuestMemory;

pub mod HostBridge;

pub mod MemoryManager;

pub mod ModuleLoader;

pub mod Runtime;

use anyhow::Result;

/// Default memory limit in megabytes.
pub const DefaultMemoryLimitMB:u64 = 512;

/// Default maximum execution time in milliseconds
pub const DefaultMaxExecutionTimeMilliseconds:u64 = 30000;

/// Default table size
pub const DefaultTableSize:u32 = 1024;

/// WASM runtime statistics
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WASMStats {
	/// Number of loaded modules
	pub modules_loaded:usize,

	/// Number of active instances
	pub active_instances:usize,

	/// Total memory used ( MB)
	pub total_memory_mb:u64,

	/// Total execution time (ms)
	pub total_execution_time_ms:u64,

	/// Number of function calls
	pub function_calls:u64,
}

impl Default for WASMStats {
	fn default() -> Self {
		Self {
			active_instances:0,

			function_calls:0,

			modules_loaded:0,

			total_execution_time_ms:0,

			total_memory_mb:0,
		}
	}
}

/// Initialize WASM runtime with default configuration.
///
/// # Examples
///
/// ```rust,no_run
/// use LibraryGrove::WASM;
///
/// # async fn example() -> anyhow::Result<()> {
/// let runtime = WASM::InitWASMRuntime().await?;
/// # Ok(())
/// # }
/// ```
///
/// # Errors
///
/// Returns an error when the WASM runtime cannot be created.
pub async fn InitWASMRuntime() -> Result<Runtime::WASMRuntime> {
	Runtime::WASMRuntime::new(Runtime::WASMConfig::default()).await
}

#[cfg(test)]
mod Test {
	use super::*;

	/// Asserts the default config carries the default memory limit.
	#[test]
	fn test_default_config() {
		assert_eq!(
			Runtime::WASMConfig::default().memory_limit_mb,
			DefaultMemoryLimitMB
		);
	}

	/// Asserts a default `WASMStats` starts with zero modules and instances.
	#[test]
	fn test_stats_default() {
		let stats = WASMStats::default();

		assert_eq!(stats.modules_loaded, 0);

		assert_eq!(stats.active_instances, 0);
	}
}
