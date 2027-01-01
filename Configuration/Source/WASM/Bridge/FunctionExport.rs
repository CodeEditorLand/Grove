//! # WASM::Bridge::FunctionExport: export host functions to WASM
//!
//! ## Contract
//!
//! - `BridgeFunctionExport` and
//!   `Contract::HostFunctionRegistry::ContractHostFunctionRegistry`: register
//!   host functions by name with a `FunctionSignature` and a
//!   `HostFunctionCallback`, keep them in a `BBTreeMap`, and track
//!   `FunctionStats` per entry.
//! - `Methods::Registration::RegisterFunction(name, signature, callback) ->
//!   Result<()>`: refuses once `max_functions` functions are registered
//!   (mechanism: `Result`).
//! - `Methods::Registration::RegisterFunctions(signatures, callbacks) ->
//!   Result<()>`: refuses mismatched vector lengths (mechanism: `Result`).
//! - `Methods::Registration::RegisterFromBridge(bridge: &HostBridgeImpl) ->
//!   Result<usize>`: copies the bridge's synchronous host functions into this
//!   registry and returns how many were copied.
//! - `Methods::Export::ExportToLinker(linker: &mut Linker<T>) -> Result<()>`:
//!   registers every function on the wasmtime linker under module `_host` with
//!   the configured `name_prefix`; refuses a function with no callback and
//!   `func_new` failures (mechanism: `Result`).
//! - `Methods::Registration::{GetFunctionNames, GetFunctionStats,
//!   UnregisterFunction, Clear}` read or mutate the registry.
//!
//! ## ABI
//!
//! - `Methods::Export::ExportSingleFunction` builds a dynamic
//!   `wasmtime::FuncType` from the registered `FunctionSignature` and registers
//!   a `Linker::func_new` wrapper: `I32`/`Ptr`/`Length` map to `i32`, `I64` to
//!   `i64`, `F32` to `f32`, `F64` to `f64`; `ReturnType::I32`/`I64`/`F32`/`F64`
//!   map to the matching result, `ReturnType::Void`/`None` to no result, and
//!   `ReturnType::String` to an `i32` pointer.
//! - A consecutive `Ptr` + `Length` parameter pair is read from the caller's
//!   exported `memory` as UTF-8 and passed to the callback as one JSON string
//!   argument; a lone `Ptr`/`Length` is passed as a JSON integer. Other
//!   parameters are passed as JSON numbers.
//! - `ReturnType::String` expects the callback's JSON reply to be a string; the
//!   wrapper allocates `[u32 LE length][UTF-8 bytes]` in guest memory through
//!   the guest's allocator export (`ExportConfig::guest_allocator`, default
//!   `__grove_alloc`) and returns the pointer. Without an allocator export the
//!   call traps.
//!
//! ## Limits
//!
//! - `FunctionStats` (`call_count`, `total_execution_ns`, `last_call_at`,
//!   `error_count`) are updated by the wrapper only when `enable_stats` is on;
//!   `ExportToLinker` exports nothing when `auto_export` is off.
//! - A callback returning `Err` does not trap: the wrapper writes a sentinel
//!   (`-1` for `I32`/`I64`, `0.0` for floats, `0` pointer for `String`, no
//!   result for `Void`) and records an error stat. A malformed callback reply
//!   or a guest-memory failure traps with a descriptive error.
//! - The `HostFunctionRegistry::bridge` handle is stored but never used.
//! - String parameters are UTF-8 only and are copied out of guest memory before
//!   the callback runs; the guest owns the buffer.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Contract`: `ExportConfig`, `FunctionStats`, `HostFunctionRegistry`,
//!   `RegisteredHostFunction`.
//! - `Methods`: `Construction`, `Conversion`, `Export`, `Registration`.
//! - `Support`: `JSONToI32`, `JSONToI64`, `JSONToF64`.
//! - `Test`: the function-export tests.

pub mod Contract;

pub mod Methods;

pub mod Support;

#[cfg(test)]
mod Test;

/// Function export for WASM
pub struct BridgeFunctionExport {
	/// Shared registry of registered host functions.
	pub(in crate::WASM::Bridge::FunctionExport) registry:
		Arc<HostFunctionRegistry>,

	/// Export policy: function limit and name prefix.
	pub(in crate::WASM::Bridge::FunctionExport) config: ExportConfig,
}

use std::sync::Arc;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use wasmtime::{Caller, Linker, Val};

use crate::WASM::Bridge::FunctionExport::Contract::{
	ExportConfig::ExportConfiguration as ExportConfig,
	HostFunctionRegistry::ContractHostFunctionRegistry as HostFunctionRegistry,
};
