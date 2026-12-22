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
//!   `name_prefix`; refuses a function with no callback and `func_wrap`
//!   failures (mechanism: `Result`).
//! - `GetFunctionNames`, `GetFunctionStats`, `UnregisterFunction` and `clear`
//!   read or mutate the registry.
//!
//! ## Limits
//!
//! - The exported wrapper is `i32 -> i32`: `ExportSingleFunction` refuses a
//!   registered function whose mapped signature is not `(i32) -> i32`
//!   (`WasmtimeSignatureFromSignature` maps `ParamType`/`ReturnType` to
//!   `wasmparser::ValType`).
//! - `FunctionStats` (`call_count`, `total_execution_ns`, `last_call_at`,
//!   `error_count`) are updated by the wrapper only when `enable_stats` is on;
//!   `ExportToLinker` exports nothing when `auto_export` is off.
//! - The `HostFunctionRegistry::bridge` handle is stored but never used.

use std::sync::Arc;

use bbtree::BBTreeMap;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use wasmtime::{Caller, Linker};

use crate::{
	WASM::HostBridge::{
		FunctionSignature,
		HostBridgeImpl,
		HostBridgeImpl as HostBridge,
		HostFunctionCallback,
		ParamType,
		ReturnType,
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
}

impl Default for ExportConfig {
	fn default() -> Self {
		Self {
			auto_export:true,

			enable_stats:true,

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
	/// `Linker::func_wrap` rejects the function.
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

	/// Export a single function to the linker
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

		let func_name_inner = func_name.clone();

		// The exported wrapper is `i32 -> i32`: refuse a signature that does
		// not match instead of exporting a wrong ABI.
		let WasmparserSignature =
			Self::WasmtimeSignatureFromSignature(&func.signature)?;

		if WasmparserSignature.params() != [wasmparser::ValType::I32]
			|| WasmparserSignature.results() != [wasmparser::ValType::I32]
		{
			return Err(anyhow::anyhow!(
				"host function '{}' has signature {:?} -> {:?}; the i32->i32 \
				 export supports only (i32) -> i32",
				name,
				WasmparserSignature.params(),
				WasmparserSignature.results()
			));
		}

		let Stats = Arc::clone(&self.registry.functions);

		let StatsKey = name.to_string();

		let StatsEnabled = self.config.enable_stats;

		// Unused `Val`-based wrapper; the `i32 -> i32` wrapper registered with
		// `func_wrap` below is the live path.
		let _wrapped_callback = move |_caller:Caller<'_, T>,

		                              args:&[wasmtime::Val]|
		      -> Result<
			Vec<wasmtime::Val>,
			wasmtime::Trap,
		> {
			let _start = std::time::Instant::now();

			// Convert args to bytes
			let args_bytes:Result<Vec<bytes::Bytes>, _> = args
				.iter()
				.map(|arg| {
					match arg {
						wasmtime::Val::I32(i) => {
							G!(serde_json::to_vec(i)
								.map(bytes::Bytes::from)
								|> Try_Anyhow("Serialization error: {}"))
						},
						wasmtime::Val::I64(i) => {
							G!(serde_json::to_vec(i)
								.map(bytes::Bytes::from)
								|> Try_Anyhow("Serialization error: {}"))
						},
						wasmtime::Val::F32(f) => {
							G!(serde_json::to_vec(f)
								.map(bytes::Bytes::from)
								|> Try_Anyhow("Serialization error: {}"))
						},
						wasmtime::Val::F64(f) => {
							G!(serde_json::to_vec(f)
								.map(bytes::Bytes::from)
								|> Try_Anyhow("Serialization error: {}"))
						},
						_ => Err(anyhow::anyhow!("Unsupported argument type")),
					}
				})
				.collect();

			let args_bytes = args_bytes.map_err(|_| {
				dev_log!(
					"wasm",
					"warn: error converting arguments for function '{}'",
					func_name_inner
				);

				wasmtime::Trap::StackOverflow
			})?;

			// Call the callback
			let result = callback(args_bytes);

			match result {
				Ok(response_bytes) => {
					// Deserialize response
					let result_val:serde_json::Value = serde_json::from_slice(
						&response_bytes,
					)
					.map_err(|_| {
						dev_log!(
							"wasm",
							"warn: error deserializing response for function \
							 '{}'",
							func_name_inner
						);

						wasmtime::Trap::StackOverflow
					})?;

					Ok(vec![
						(match result_val {
							serde_json::Value::Number(n) => {
								match n.as_i64() {
									Some(i) => wasmtime::Val::I32(i as i32),

									_ => {
										match n.as_f64() {
											Some(f) => {
												wasmtime::Val::I64(f as i64)
											},

											_ => {
												dev_log!(
													"wasm",
													"warn: invalid number format \
												 for function '{}'",
													func_name_inner
												);

												return Err(
												wasmtime::Trap::StackOverflow,
											);
											},
										}
									},
								}
							},

							_ => {
								dev_log!(
									"wasm",
									"warn: unsupported response type for function \
								 '{}'",
									func_name_inner
								);

								return Err(wasmtime::Trap::StackOverflow);
							},
						}),
					])
				},

				Err(e) => {
					// Error handling
					dev_log!(
						"wasm",
						"host function '{}' returned error: {}",
						func_name_inner,
						e
					);

					Err(wasmtime::Trap::StackOverflow)
				},
			}
		};

		// Unused placeholder signature; the live export below is `i32 -> i32`.
		let _wasmparser_signature = wasmparser::FuncType::new(
			[wasmparser::ValType::I32],
			[wasmparser::ValType::I32],
		);

		// Register host function with the linker using simple i32->i32
		// signature In Wasmtime 20, func_wrap expects parameters to be
		// inferred from the closure signature
		let func_name_for_logging = func_name.clone();

		linker
			.func_wrap(
				"_host", // Module name for host functions
				&func_name,
				move |_caller:wasmtime::Caller<'_, T>,

				      input_param:i32|
				      -> i32 {
					// Time the call for the completion log and stats
					let start = std::time::Instant::now();

					// Convert input parameter to bytes for callback
					let args_bytes = match serde_json::to_vec(&input_param)
						.map(bytes::Bytes::from)
					{
						Ok(b) => b,
						Err(e) => {
							dev_log!(
								"wasm",
								"warn: serialization error for function '{}': \
								 {}",
								func_name_for_logging,
								e
							);

							Self::RecordStats(
								&Stats,
								&StatsKey,
								StatsEnabled,
								start.elapsed().as_micros() as u64,
								true,
							);

							return -1i32;
						},
					};

					// Call the registered callback
					let result = callback(vec![args_bytes]);

					match result {
						Ok(response_bytes) => {
							// Deserialize response
							let result_val:serde_json::Value = G!(Take_Ok(
								serde_json::from_slice(&response_bytes),
								v,
								_,
								{
									dev_log!(
										"wasm",
										"warn: error deserializing response \
										 for function '{}'",
										func_name_for_logging
									);

									return -1i32;
								}
							));

							// Extract result value
							let ret_val = match result_val {
								serde_json::Value::Number(n) => {
									match n.as_i64() {
										Some(i) => i as i32,

										_ => {
											match n.as_f64() {
												Some(f) => f as i32,

												_ => {
													dev_log!(
														"wasm",
														"warn: invalid number \
														 format for function \
														 '{}'",
														func_name_for_logging
													);

													-1i32
												},
											}
										},
									}
								},
								serde_json::Value::Bool(b) => {
									if b {
										1i32
									} else {
										0i32
									}
								},
								_ => {
									dev_log!(
										"wasm",
										"warn: unsupported response type for \
										 function '{}', expected number or \
										 bool",
										func_name_for_logging
									);

									-1i32
								},
							};

							// Log successful call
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

							ret_val
						},
						Err(e) => {
							// Error handling - return error code to WASM caller
							dev_log!(
								"wasm",
								"[FunctionExport] Host function '{}' returned \
								 error: {}",
								func_name_for_logging,
								e
							);

							Self::RecordStats(
								&Stats,
								&StatsKey,
								StatsEnabled,
								start.elapsed().as_micros() as u64,
								true,
							);

							// Return -1 to indicate error to WASM caller
							-1i32
						},
					}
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

	/// Convert our signature to the wasmparser `FuncType` Wasmtime uses.
	fn WasmtimeSignatureFromSignature(
		sig:&FunctionSignature,
	) -> Result<wasmparser::FuncType> {
		let Results:Vec<wasmparser::ValType> = match &sig.return_type {
			Some(ReturnType::I32) => vec![wasmparser::ValType::I32],

			Some(ReturnType::I64) => vec![wasmparser::ValType::I64],

			Some(ReturnType::F32) => vec![wasmparser::ValType::F32],

			Some(ReturnType::F64) => vec![wasmparser::ValType::F64],

			Some(ReturnType::Void) | None => Vec::new(),
		};

		Ok(wasmparser::FuncType::new(
			{
				let Eliminated:Vec<wasmparser::ValType> = sig
					.param_types
					.iter()
					.map(|Each| {
						match Each {
							ParamType::I32
							| ParamType::Ptr
							| ParamType::Length => wasmparser::ValType::I32,

							ParamType::I64 => wasmparser::ValType::I64,

							ParamType::F32 => wasmparser::ValType::F32,

							ParamType::F64 => wasmparser::ValType::F64,
						}
					})
					.collect();

				Eliminated
			},
			Results,
		))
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
}
