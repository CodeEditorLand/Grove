//! # Transport::Channel::WASMTransport: direct WASM module communication
//!
//! ## Contract
//!
//! - `Methods::Construction::{New, WithConfig}`: async; build a WASM runtime,
//!   memory manager and host bridge and start connected.
//! - `TransportStrategy` implementation: `connect` sets the flag; `close`
//!   clears it; `send` parses
//!   `module_id:function_name:<base64_arg>[,<base64_arg>...]` and calls
//!   `CallWASMFunction` with one `Bytes` argument per comma-separated base64
//!   segment (a single base64 blob remains one argument); `SendNoResponse`
//!   delegates to `send`.
//! - `Methods::Execution::LoadModule(module_id, wasm_bytes) -> Result<()>`:
//!   compiles the bytes with the runtime, instantiates the module in a fresh
//!   store with the runtime's linker (WASI preview1 when enabled) and records
//!   the instance and its metadata; refuses duplicate module ids.
//! - `Methods::Execution::CallWASMFunction(module_id, function_name, args) ->
//!   Result<Bytes>`: refuses an unknown module (`G!(Guard(...))`) or an unknown
//!   export, marshals `args` through
//!   `HostBridge::Codec::MarshalArgsWithGuest::Fn` against the instance's
//!   `memory`/`__grove_alloc` exports (so strings and structured values become
//!   length-prefixed guest pointers), calls the export through Wasmtime and
//!   unmarshals the first result through
//!   `HostBridge::Codec::UnmarshalReturn::Fn`; records call and transport
//!   statistics.
//! - `IsConnected()` is a relaxed `AtomicBool` load, never a lock.
//! - `send` refuses a disconnected transport (`NotConnected`), invalid UTF-8,
//!   fewer than three colon-separated fields or invalid base64
//!   (`InvalidRequest`), and a call failure (`FunctionCallFailed`) (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - `GetWASMStats` aggregates the live module and instance registries:
//!   `modules_loaded` counts loaded modules, `active_instances` counts live
//!   instances, `function_calls` sums the per-function call counters and
//!   `total_execution_time_ms` sums their recorded durations. Failed calls
//!   increment the per-function and transport error counters.
//! - Only the first result of a multi-value export is unmarshalled; a void
//!   export returns empty `Bytes`.
//! - String/structured arguments require the guest to export `memory` and
//!   `__grove_alloc`; numeric arguments need neither.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Contract`: `FunctionCallStats`, `ModuleInstance`, `WASMModuleInfo`,
//!   `WASMTransportError`.
//! - `Methods`: `Construction`, `Execution`, `Metadata`.
//! - `TransportStrategy`: the trait impl.
//! - `Test`: the transport tests.

pub mod Contract;

pub mod Methods;

pub mod TransportStrategy;

#[cfg(test)]
mod Test;

/// WASM transport for direct module communication
#[derive(Clone, Debug)]
pub struct ChannelWASMTransport {
	/// WASM runtime
	pub(in crate::Transport::Channel::WASMTransport) runtime: Arc<WASMRuntime>,

	/// Memory manager
	pub(in crate::Transport::Channel::WASMTransport) memory_manager:
		Arc<RwLock<MemoryManagerImpl>>,

	/// Host bridge for communication
	pub(in crate::Transport::Channel::WASMTransport) bridge:
		Arc<HostBridgeImpl>,

	/// Loaded modules, keyed by module id.
	pub(in crate::Transport::Channel::WASMTransport) modules:
		Arc<std::sync::Mutex<BBTreeMap<String, WASMModuleInfo>>>,

	/// Instantiated modules, keyed by module id.
	pub(in crate::Transport::Channel::WASMTransport) instances:
		Arc<std::sync::Mutex<BBTreeMap<String, ModuleInstance>>>,

	/// Transport configuration
	pub(in crate::Transport::Channel::WASMTransport) config: TransportConfig,

	/// Connection state
	///
	/// A plain flag, not a `RwLock`: `TransportStrategy::IsConnected` is a
	/// synchronous trait method, so a lock here could only be read by blocking
	/// on it - which panics when the caller is a runtime thread (`send` and
	/// `SendNoResponse` are async). An atomic removes the lock, the panic,
	/// and the false `NotConnected` that a non-blocking `try_read` would
	/// report under contention.
	pub(in crate::Transport::Channel::WASMTransport) connected: Arc<AtomicBool>,

	/// Transport statistics
	pub(in crate::Transport::Channel::WASMTransport) stats:
		Arc<RwLock<TransportStats>>,
}

use std::{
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
		Channel::WASMTransport::Contract::{
			FunctionCallStats::ContractFunctionCallStats as FunctionCallStats,
			ModuleInstance::ContractModuleInstance as ModuleInstance,
			WASMModuleInfo::ContractWASMModuleInfo as WASMModuleInfo,
		},
		Strategy::TransportStats::StrategyTransportStats as TransportStats,
		TransportConfig::TransportConfiguration as TransportConfig,
	},
	WASM::{
		Bridge::HostBridge::BridgeHostBridge as HostBridgeImpl,
		Engine::{
			MemoryManager::EngineMemoryManager as MemoryManagerImpl,
			Runtime::EngineRuntime as WASMRuntime,
		},
	},
};
