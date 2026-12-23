//! # WASM::FunctionExport: export host functions to WASM
//!
//! ## Contract
//!
//! - `HostFunctionRegistry` and `FunctionExportImpl`: register host functions
//!   by name with a `FunctionSignature` and a `HostFunctionCallback`, keep them
//!   in a `BBTreeMap`, and track `FunctionStats` per entry.
//! - `FunctionExportImpl::RegisterFunction(name, signature, callback) ->
//!   Result<()>`: refuses once `max_functions` functions are registered
//!   (mechanism: `Result`).
//! - `RegisterFunctions(signatures, callbacks) -> Result<()>`: refuses
//!   mismatched vector lengths (mechanism: `Result`).
//! - `RegisterFromBridge(bridge: &HostBridgeImpl) -> Result<usize>`: copies the
//!   bridge's synchronous host functions into this registry and returns how
//!   many were copied.
//! - `ExportToLinker(linker: &mut Linker<T>) -> Result<()>`: registers every
//!   function on the wasmtime linker under module `_host` with the configured
//!   `name_prefix`; refuses a function with no callback and `func_new`
//!   failures (mechanism: `Result`).
//! - `GetFunctionNames`, `GetFunctionStats`, `UnregisterFunction` and `clear`
//!   read or mutate the registry.
//!
//! ## ABI
//!
//! - `ExportSingleFunction` builds a dynamic `wasmtime::FuncType` from the
//!   registered `FunctionSignature` and registers a `Linker::func_new`
//!   wrapper: `I32`/`Ptr`/`Length` map to `i32`, `I64` to `i64`, `F32` to
//!   `f32`, `F64` to `f64`; `ReturnType::I32`/`I64`/`F32`/`F64` map to the
//!   matching result, `ReturnType::Void`/`None` to no result, and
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
//! - String parameters are UTF-8 only and are copied out of guest memory
//!   before the callback runs; the guest owns the buffer.

use std::sync::Arc;

use bbtree::BBTreeMap;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use wasmtime::{Caller, Linker, Val};

use crate::{
	WASM::{
		GuestMemory::{
			DefaultMemoryExport,
			GuestMemoryContext,
		},
		HostBridge::{
			FunctionSignature,
			HostBridgeImpl,
			HostBridgeImpl as HostBridge,
			HostFunctionCallback,
			ParamType,
			ReturnType,
		},
	},
	dev_log,
};

/// Host function registry for WASM exports
pub struct HostFunctionRegistry {
	/// Registered host functions
	functions:Arc<BBTreeMap<String, RegisteredHostFunction>>,

	/// Associated host bridge
	bridge:Arc<HostBridge>,
}

/// Registered host function with metadata
#[derive(Debug, Clone)]
struct RegisteredHostFunction {
	/// Function name
	name:String,

	/// Function signature
	signature:FunctionSignature,

	/// Synchronous callback
	callback:Option<HostFunctionCallback>,

	/// Registration timestamp
	registered_at:u64,

	/// Call statistics
	stats:FunctionStats,
}

/// Function statistics
#[derive(Debug, Clone, Default)]
pub struct FunctionStats {
	/// Number of times called
	pub call_count:u64,

	/// Total execution time in nanoseconds
	pub total_execution_ns:u64,

	/// Last call timestamp
	pub last_call_at:Option<u64>,

	/// Number of errors
	pub error_count:u64,
}

/// Export configuration for WASM functions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportConfig {
	/// Enable function export by default
	pub auto_export:bool,

	/// Enable timing statistics
	pub enable_stats:bool,

	/// Maximum number of functions that can be exported
	pub max_functions:usize,

	/// Function name prefix for exports
	pub name_prefix:Option<String>,

	/// Guest allocator export used for string returns; `None` disables string
	/// returns (they trap when called).
	pub guest_allocator:Option<String>,
}

impl Default for ExportConfig {
	fn default() -> Self {
		Self {
			auto_export:true,

			enable_stats:true,

			guest_allocator:Some("__grove_alloc".to_string()),

			max_functions:1000,

			name_prefix:Some("host_".to_string()),
		}
	}
}

/// Function export for WASM
pub struct FunctionExportImpl {
	/// Shared registry of registered host functions.
	registry:Arc<HostFunctionRegistry>,

	/// Export policy: function limit and name prefix.
	config:ExportConfig,
}

impl FunctionExportImpl {
	/// Create a new function export manager
	pub fn new(bridge:Arc<HostBridge>) -> Self {
		Self {
			config:ExportConfig::default(),

			registry:Arc::new(HostFunctionRegistry {
				bridge,
				functions:Arc::new(BBTreeMap::new()),
			}),
		}
	}

	/// Create with custom configuration
	pub fn WithConfig(bridge:Arc<HostBridge>, config:ExportConfig) -> Self {
		Self {
			config,

			registry:Arc::new(HostFunctionRegistry {
				bridge,
				functions:Arc::new(BBTreeMap::new()),
			}),
		}
	}

	/// Register a host function for export to WASM
	///
	/// # Errors
	///
	/// Returns an error when `max_functions` functions are already registered
	/// or the system clock is before the Unix epoch.
	pub async fn RegisterFunction(
		&self,

		name:&str,

		signature:FunctionSignature,

		callback:HostFunctionCallback,
	) -> Result<()> {
		dev_log!("wasm", "Registering host function for export: {}", name);

		// Check max function limit
		let mut Count = 0usize;

		let _ = self.registry.functions.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		if Count >= self.config.max_functions {
			return Err(anyhow::anyhow!(
				"Maximum number of exported functions reached: {}",
				self.config.max_functions
			));
		}

		let registered_at = std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)?
			.as_secs();

		let _ = self.registry.functions.insert(
			name.to_string(),
			RegisteredHostFunction {
				callback:Some(callback),
				name:name.to_string(),
				registered_at,
				signature,
				stats:FunctionStats::default(),
			},
		);

		dev_log!("wasm", "Host function registered for WASM export: {}", name);

		Ok(())
	}

	/// Register multiple host functions
	///
	/// # Errors
	///
	/// Returns an error when the two vectors have different lengths or a
	/// registration fails.
	pub async fn RegisterFunctions(
		&self,

		signatures:Vec<FunctionSignature>,

		callbacks:Vec<HostFunctionCallback>,
	) -> Result<()> {
		if signatures.len() != callbacks.len() {
			return Err(anyhow::anyhow!(
				"Number of signatures must match number of callbacks"
			));
		}

		for (sig, callback) in signatures.into_iter().zip(callbacks) {
			let name = sig.name.clone();

			self.RegisterFunction(&name, sig, callback).await?;
		}

		Ok(())
	}

	/// Copy the bridge's synchronous host functions into this export registry.
	///
	/// # Errors
	///
	/// Returns an error when `max_functions` is reached while copying.
	pub async fn RegisterFromBridge(
		&self,

		bridge:&HostBridgeImpl,
	) -> Result<usize> {
		let mut Count = 0usize;

		for (Name, Signature, Callback) in bridge.SnapshotSyncFunctions() {
			self.RegisterFunction(&Name, Signature, Callback).await?;

			Count += 1;
		}

		Ok(Count)
	}

	/// Export all registered functions to a WASMtime linker
	///
	/// # Errors
	///
	/// Returns an error when a registered function has no callback or
	/// `Linker::func_new` rejects the function.
	pub async fn ExportToLinker<T>(&self, linker:&mut Linker<T>) -> Result<()>
	where
		T: Send + 'static, {
		if !self.config.auto_export {
			dev_log!("wasm", "auto_export is off; no host functions exported");

			return Ok(());
		}

		let mut Count = 0usize;

		let _ = self.registry.functions.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		dev_log!("wasm", "Exporting {} host functions to linker", Count);

		let Functions:Vec<(String, RegisteredHostFunction)> =
			self.registry.functions.range_cloned::<String, _>(..).collect();

		for (name, func) in &Functions {
			self.ExportSingleFunction(linker, name, func)?;
		}

		dev_log!("wasm", "All host functions exported to linker");

		Ok(())
	}

	/// Export a single function to the linker with the ABI its signature
	/// declares.
	fn ExportSingleFunction<T>(
		&self,

		linker:&mut Linker<T>,

		name:&str,

		func:&RegisteredHostFunction,
	) -> Result<()>
	where
		T: Send + 'static, {
		dev_log!("wasm", "Exporting function: {}", name);

		let callback = func.callback.ok_or_else(|| {
			anyhow::anyhow!("No callback available for function: {}", name)
		})?;

		let func_name = match &self.config.name_prefix {
			Some(prefix) => {
				format!("{}{}", prefix, name)
			},

			None => name.to_string(),
		};

		let func_name_for_debug = func_name.clone();

		let (Params, Results) =
			Self::WasmtimeTypesFromSignature(&func.signature);

		let WasmType =
			wasmtime::FuncType::new(linker.engine(), Params, Results);

		let Signature = func.signature.clone();

		let Stats = Arc::clone(&self.registry.functions);

		let StatsKey = name.to_string();

		let StatsEnabled = self.config.enable_stats;

		let AllocatorExport = self.config.guest_allocator.clone();

		let func_name_for_logging = func_name.clone();

		linker
			.func_new(
				"_host", // Module name for host functions
				&func_name,
				WasmType,
				move |mut caller:Caller<'_, T>,
				      args:&[Val],
				      results:&mut [Val]|
				      -> wasmtime::Result<()> {
					let start = std::time::Instant::now();

					let args_bytes = match Self::ConvertArgsFromGuest(
						&Signature,
						&mut caller,
						args,
					) {
						Ok(bytes) => bytes,

						Err(error) => {
							dev_log!(
								"wasm",
								"warn: argument conversion failed for \
								 function '{}': {}",
								func_name_for_logging,
								error
							);

							Self::RecordStats(
								&Stats,
								&StatsKey,
								StatsEnabled,
								start.elapsed().as_micros() as u64,
								true,
							);

							return Err(wasmtime::Error::msg(format!(
								"host function '{}' argument conversion \
								 failed: {}",
								func_name_for_logging, error
							)));
						},
					};

					let response_bytes = match callback(args_bytes) {
						Ok(bytes) => bytes,

						Err(error) => {
							dev_log!(
								"wasm",
								"[FunctionExport] Host function '{}' returned \
								 error: {}",
								func_name_for_logging,
								error
							);

							Self::RecordStats(
								&Stats,
								&StatsKey,
								StatsEnabled,
								start.elapsed().as_micros() as u64,
								true,
							);

							if let Some(slot) = results.get_mut(0) {
								*slot = Self::ErrorSentinel(&Signature);
							}

							return Ok(());
						},
					};

					let return_type = Signature
						.return_type
						.unwrap_or(ReturnType::Void);

					if matches!(return_type, ReturnType::Void) {
						let duration = start.elapsed();

						Self::RecordStats(
							&Stats,
							&StatsKey,
							StatsEnabled,
							duration.as_micros() as u64,
							false,
						);

						dev_log!(
							"wasm",
							"[FunctionExport] Host function '{}' executed \
							 successfully in {}µs",
							func_name_for_logging,
							duration.as_micros()
						);

						return Ok(());
					}

					let response:serde_json::Value = match serde_json::from_slice(
						&response_bytes,
					) {
						Ok(value) => value,

						Err(error) => {
							dev_log!(
								"wasm",
								"warn: error deserializing response for \
								 function '{}': {}",
								func_name_for_logging,
								error
							);

							Self::RecordStats(
								&Stats,
								&StatsKey,
								StatsEnabled,
								start.elapsed().as_micros() as u64,
								true,
							);

							return Err(wasmtime::Error::msg(format!(
								"host function '{}' returned invalid JSON: {}",
								func_name_for_logging, error
							)));
						},
					};

					let converted = match Self::ConvertReturnForGuest(
						&return_type,
						&response,
						&mut caller,
						AllocatorExport.as_deref(),
					) {
						Ok(value) => value,

						Err(error) => {
							dev_log!(
								"wasm",
								"warn: return conversion failed for function \
								 '{}': {}",
								func_name_for_logging,
								error
							);

							Self::RecordStats(
								&Stats,
								&StatsKey,
								StatsEnabled,
								start.elapsed().as_micros() as u64,
								true,
							);

							return Err(wasmtime::Error::msg(format!(
								"host function '{}' return conversion failed: \
								 {}",
								func_name_for_logging, error
							)));
						},
					};

					if let Some(slot) = results.get_mut(0) {
						*slot = converted;
					}

					let duration = start.elapsed();

					Self::RecordStats(
						&Stats,
						&StatsKey,
						StatsEnabled,
						duration.as_micros() as u64,
						false,
					);

					dev_log!(
						"wasm",
						"[FunctionExport] Host function '{}' executed \
						 successfully in {}µs",
						func_name_for_logging,
						duration.as_micros()
					);

					Ok(())
				},
			)
			.map_err(|e| {
				dev_log!(
					"wasm",
					"warn: [FunctionExport] failed to wrap host function \
					 '{}': {}",
					func_name_for_debug,
					e
				);

				e
			})?;

		dev_log!(
			"wasm",
			"[FunctionExport] Host function '{}' registered successfully",
			func_name_for_debug
		);

		Ok(())
	}

	/// Convert our signature to the wasmtime `ValType` lists.
	fn WasmtimeTypesFromSignature(
		sig:&FunctionSignature,
	) -> (Vec<wasmtime::ValType>, Vec<wasmtime::ValType>) {
		let Params = sig
			.param_types
			.iter()
			.map(|Each| {
				match Each {
					ParamType::I32
					| ParamType::Ptr
					| ParamType::Length => wasmtime::ValType::I32,

					ParamType::I64 => wasmtime::ValType::I64,

					ParamType::F32 => wasmtime::ValType::F32,

					ParamType::F64 => wasmtime::ValType::F64,
				}
			})
			.collect();

		let Results = match &sig.return_type {
			Some(ReturnType::I32) => vec![wasmtime::ValType::I32],

			Some(ReturnType::I64) => vec![wasmtime::ValType::I64],

			Some(ReturnType::F32) => vec![wasmtime::ValType::F32],

			Some(ReturnType::F64) => vec![wasmtime::ValType::F64],

			Some(ReturnType::String) => vec![wasmtime::ValType::I32],

			Some(ReturnType::Void) | None => Vec::new(),
		};

		(Params, Results)
	}

	/// Convert guest arguments into the callback's JSON byte arguments.
	fn ConvertArgsFromGuest<T: 'static>(
		signature:&FunctionSignature,

		caller:&mut Caller<'_, T>,

		args:&[Val],
	) -> Result<Vec<bytes::Bytes>> {
		let mut Out = Vec::new();

		let mut Index = 0usize;

		let mut ParamIndex = 0usize;

		while ParamIndex < signature.param_types.len() {
			let Param = signature.param_types[ParamIndex];

			match Param {
				ParamType::Ptr
					if matches!(
						signature.param_types.get(ParamIndex + 1),
						Some(&ParamType::Length)
					) =>
				{
					let Pointer = match args.get(Index) {
						Some(Val::I32(value)) if *value >= 0 => *value as u32,

						_ => {
							return Err(anyhow::anyhow!(
								"parameter {} (ptr) is not a non-negative i32",
								Index
							))
						},
					};

					let Length = match args.get(Index + 1) {
						Some(Val::I32(value)) if *value >= 0 => *value as u32,

						_ => {
							return Err(anyhow::anyhow!(
								"parameter {} (length) is not a non-negative \
								 i32",
								Index + 1
							))
						},
					};

					let Bytes = caller.ReadBytes(
						DefaultMemoryExport,
						Pointer,
						Length,
					)?;

					let Text = String::from_utf8(Bytes).map_err(|error| {
						anyhow::anyhow!(
							"parameter {} is not UTF-8: {}",
							Index,
							error
						)
					})?;

					Out.push(bytes::Bytes::from(serde_json::to_vec(&Text)?));

					Index += 2;

					ParamIndex += 2;
				},

				ParamType::I32 | ParamType::Ptr | ParamType::Length => {
					let Value = match args.get(Index) {
						Some(Val::I32(value)) => *value,

						_ => {
							return Err(anyhow::anyhow!(
								"parameter {} is not i32",
								Index
							))
						},
					};

					Out.push(bytes::Bytes::from(serde_json::to_vec(&Value)?));

					Index += 1;

					ParamIndex += 1;
				},

				ParamType::I64 => {
					let Value = match args.get(Index) {
						Some(Val::I64(value)) => *value,

						_ => {
							return Err(anyhow::anyhow!(
								"parameter {} is not i64",
								Index
							))
						},
					};

					Out.push(bytes::Bytes::from(serde_json::to_vec(&Value)?));

					Index += 1;

					ParamIndex += 1;
				},

				ParamType::F32 => {
					let Value = match args.get(Index) {
						Some(Val::F32(bits)) => f32::from_bits(*bits),

						_ => {
							return Err(anyhow::anyhow!(
								"parameter {} is not f32",
								Index
							))
						},
					};

					Out.push(bytes::Bytes::from(serde_json::to_vec(&Value)?));

					Index += 1;

					ParamIndex += 1;
				},

				ParamType::F64 => {
					let Value = match args.get(Index) {
						Some(Val::F64(bits)) => f64::from_bits(*bits),

						_ => {
							return Err(anyhow::anyhow!(
								"parameter {} is not f64",
								Index
							))
						},
					};

					Out.push(bytes::Bytes::from(serde_json::to_vec(&Value)?));

					Index += 1;

					ParamIndex += 1;
				},
			}
		}

		Ok(Out)
	}

	/// Convert a callback's JSON reply to the guest result value.
	fn ConvertReturnForGuest<T: 'static>(
		return_type:&ReturnType,

		value:&serde_json::Value,

		caller:&mut Caller<'_, T>,

		allocator_export:Option<&str>,
	) -> Result<Val> {
		match return_type {
			ReturnType::Void => Ok(Val::I32(0)),

			ReturnType::I32 => Ok(Val::I32(JsonToI32(value)?)),

			ReturnType::I64 => Ok(Val::I64(JsonToI64(value)?)),

			ReturnType::F32 => {
				Ok(Val::F32((JsonToF64(value)? as f32).to_bits()))
			},

			ReturnType::F64 => Ok(Val::F64(JsonToF64(value)?.to_bits())),

			ReturnType::String => {
				let Text = value.as_str().ok_or_else(|| {
					anyhow::anyhow!(
						"string return expects a JSON string, got {}",
						value
					)
				})?;

				let Allocator = allocator_export.ok_or_else(|| {
					anyhow::anyhow!(
						"string return requires ExportConfig::guest_allocator"
					)
				})?;

				let Pointer = caller.AllocateLengthPrefixedString(
					Allocator,
					DefaultMemoryExport,
					Text,
				)?;

				Ok(Val::I32(Pointer as i32))
			},
		}
	}

	/// Value written to the guest when the callback returns `Err`.
	fn ErrorSentinel(signature:&FunctionSignature) -> Val {
		match signature.return_type.unwrap_or(ReturnType::Void) {
			ReturnType::I32 => Val::I32(-1),

			ReturnType::I64 => Val::I64(-1),

			ReturnType::F32 => Val::F32(0.0f32.to_bits()),

			ReturnType::F64 => Val::F64(0.0f64.to_bits()),

			ReturnType::String => Val::I32(0),

			ReturnType::Void => Val::I32(0),
		}
	}

	/// Record one call in a function's `FunctionStats` when stats are on.
	fn RecordStats(
		Stats:&Arc<BBTreeMap<String, RegisteredHostFunction>>,

		Key:&str,

		Enabled:bool,

		Micros:u64,

		Failed:bool,
	) {
		if !Enabled {
			return;
		}

		let Now = std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|d| d.as_secs())
			.unwrap_or(0);

		let _ = Stats.update(Key, |_, Entry| {
			Entry.stats.call_count += 1;

			Entry.stats.total_execution_ns = Entry
				.stats
				.total_execution_ns
				.saturating_add(Micros.saturating_mul(1_000));

			Entry.stats.last_call_at = Some(Now);

			if Failed {
				Entry.stats.error_count += 1;
			}
		});
	}

	/// Get all registered function names
	pub async fn GetFunctionNames(&self) -> Vec<String> {
		self.registry
			.functions
			.range_cloned::<String, _>(..)
			.map(|(Name, _)| Name)
			.collect()
	}

	/// Get function statistics
	pub async fn GetFunctionStats(&self, name:&str) -> Option<FunctionStats> {
		self.registry.functions.read(name, |_, f| f.stats.clone())
	}

	/// Unregister a function
	pub async fn UnregisterFunction(&self, name:&str) -> Result<bool> {
		let removed = self.registry.functions.remove(name).is_some();

		if removed {
			dev_log!("wasm", "Unregistered host function: {}", name);
		} else {
			dev_log!(
				"wasm",
				"warn: attempted to unregister non-existent function: {}",
				name
			);
		}

		Ok(removed)
	}

	/// Clear all registered functions
	pub async fn clear(&self) {
		dev_log!("wasm", "Clearing all registered host functions");

		let mut Names:Vec<String> = Vec::new();

		let _ = self.registry.functions.scan::<String, ()>(.., |Name, _| {
			Names.push(Name.clone());

			std::ops::ControlFlow::Continue(())
		});

		for Name in Names {
			self.registry.functions.remove(&Name);
		}
	}
}

/// Convert a JSON number or boolean to an `i32`.
fn JsonToI32(value:&serde_json::Value) -> Result<i32> {
	match value {
		serde_json::Value::Number(n) => {
			match n.as_i64() {
				Some(i) => Ok(i as i32),

				None => {
					match n.as_f64() {
						Some(f) => Ok(f as i32),

						None => Err(anyhow::anyhow!("Invalid number value")),
					}
				},
			}
		},

		serde_json::Value::Bool(b) => Ok(if *b { 1 } else { 0 }),

		_ => Err(anyhow::anyhow!(
			"expected a JSON number or boolean for i32, got {}",
			value
		)),
	}
}

/// Convert a JSON number or boolean to an `i64`.
fn JsonToI64(value:&serde_json::Value) -> Result<i64> {
	match value {
		serde_json::Value::Number(n) => {
			match n.as_i64() {
				Some(i) => Ok(i),

				None => {
					match n.as_f64() {
						Some(f) => Ok(f as i64),

						None => Err(anyhow::anyhow!("Invalid number value")),
					}
				},
			}
		},

		serde_json::Value::Bool(b) => Ok(if *b { 1 } else { 0 }),

		_ => Err(anyhow::anyhow!(
			"expected a JSON number or boolean for i64, got {}",
			value
		)),
	}
}

/// Convert a JSON number or boolean to an `f64`.
fn JsonToF64(value:&serde_json::Value) -> Result<f64> {
	match value {
		serde_json::Value::Number(n) => {
			n.as_f64().ok_or_else(|| anyhow::anyhow!("Invalid number value"))
		},

		serde_json::Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),

		_ => Err(anyhow::anyhow!(
			"expected a JSON number or boolean for f64, got {}",
			value
		)),
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	/// Asserts a fresh export manager has no registered functions.
	#[tokio::test]
	async fn test_function_export_creation() {
		assert_eq!(
			FunctionExportImpl::new(Arc::new(HostBridgeImpl::new()))
				.GetFunctionNames()
				.await
				.len(),
			0
		);
	}

	/// Asserts registering a function adds it to the registry.
	#[tokio::test]
	async fn test_register_function() {
		let export = FunctionExportImpl::new(Arc::new(HostBridgeImpl::new()));

		let result:anyhow::Result<()> = export
			.RegisterFunction(
				"echo",
				FunctionSignature {
					is_async:false,

					name:"echo".to_string(),

					param_types:vec![ParamType::I32],

					return_type:Some(ReturnType::I32),
				},
				|args:Vec<bytes::Bytes>| {
					Ok(args.get(0).cloned().unwrap_or(bytes::Bytes::new()))
				},
			)
			.await;

		assert!(result.is_ok());

		assert_eq!(export.GetFunctionNames().await.len(), 1);
	}

	/// Asserts unregistering a known function reports `true` and removes it.
	#[tokio::test]
	async fn test_unregister_function() {
		let export = FunctionExportImpl::new(Arc::new(HostBridgeImpl::new()));

		let _:anyhow::Result<()> = export
			.RegisterFunction(
				"test",
				FunctionSignature {
					is_async:false,

					name:"test".to_string(),

					param_types:vec![ParamType::I32],

					return_type:Some(ReturnType::I32),
				},
				|_:Vec<bytes::Bytes>| Ok(bytes::Bytes::new()),
			)
			.await;

		let result:bool = export.UnregisterFunction("test").await.unwrap();

		assert!(result);

		assert_eq!(export.GetFunctionNames().await.len(), 0);
	}

	/// Asserts the default export config enables export and allows 1000
	/// functions.
	#[test]
	fn test_export_config_default() {
		let config = ExportConfig::default();

		assert_eq!(config.auto_export, true);

		assert_eq!(config.max_functions, 1000);
	}

	/// Asserts a default `FunctionStats` starts at zero calls and errors.
	#[test]
	fn test_function_stats_default() {
		let stats = FunctionStats::default();

		assert_eq!(stats.call_count, 0);

		assert_eq!(stats.error_count, 0);
	}

	/// The FunctionExport ABI maps every `ParamType`/`ReturnType` variant to
	/// its wasmtime value type, with `Void`/`None` producing no result.
	#[test]
	fn test_wasmtime_types_from_signature() {
		let Signature = FunctionSignature {
			is_async:false,

			name:"abi".to_string(),

			param_types:vec![
				ParamType::I32,
				ParamType::Ptr,
				ParamType::Length,
				ParamType::I64,
				ParamType::F32,
				ParamType::F64,
			],

			return_type:Some(ReturnType::I64),
		};

		let (Params, Results) =
			FunctionExportImpl::WasmtimeTypesFromSignature(&Signature);

		assert_eq!(
			Params,
			vec![
				wasmtime::ValType::I32,
				wasmtime::ValType::I32,
				wasmtime::ValType::I32,
				wasmtime::ValType::I64,
				wasmtime::ValType::F32,
				wasmtime::ValType::F64,
			]
		);

		assert_eq!(Results, vec![wasmtime::ValType::I64]);

		for (Return, Expected) in [
			(Some(ReturnType::I32), vec![wasmtime::ValType::I32]),
			(Some(ReturnType::I64), vec![wasmtime::ValType::I64]),
			(Some(ReturnType::F32), vec![wasmtime::ValType::F32]),
			(Some(ReturnType::F64), vec![wasmtime::ValType::F64]),
			(Some(ReturnType::String), vec![wasmtime::ValType::I32]),
			(Some(ReturnType::Void), Vec::new()),
			(None, Vec::new()),
		] {
			let Signature = FunctionSignature {
				is_async:false,

				name:"return".to_string(),

				param_types:Vec::new(),

				return_type:Return,
			};

			let (_, Results) =
				FunctionExportImpl::WasmtimeTypesFromSignature(&Signature);

			assert_eq!(Results, Expected, "{Return:?}");
		}
	}

	/// The ABI JSON conversions accept numbers and booleans and refuse other
	/// JSON values.
	#[test]
	fn test_json_abi_conversions() {
		assert_eq!(JsonToI32(&serde_json::json!(7)).unwrap(), 7);
		assert_eq!(JsonToI32(&serde_json::json!(true)).unwrap(), 1);
		assert_eq!(JsonToI32(&serde_json::json!(false)).unwrap(), 0);
		assert_eq!(JsonToI32(&serde_json::json!(2.9)).unwrap(), 2);
		assert!(JsonToI32(&serde_json::json!("7")).is_err());

		assert_eq!(JsonToI64(&serde_json::json!(9_000_000_000i64)).unwrap(), 9_000_000_000);
		assert_eq!(JsonToI64(&serde_json::json!(true)).unwrap(), 1);
		assert!(JsonToI64(&serde_json::json!("7")).is_err());

		assert_eq!(JsonToF64(&serde_json::json!(1.5)).unwrap(), 1.5);
		assert_eq!(JsonToF64(&serde_json::json!(true)).unwrap(), 1.0);
		assert!(JsonToF64(&serde_json::json!("1.5")).is_err());
	}
}
