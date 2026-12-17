//! # WASM::FunctionExport: export host functions to WASM
//!
//! ## What this is
//!
//! The `HostFunctionRegistry` that registers and manages host functions WASM
//! modules can call, backed by the host bridge and its `FunctionSignature`
//! types.
//!
//! ## What it refuses
//!
//! - Nothing at this level: registration and lookup errors surface through
//!   `anyhow::Result` and the bridge's typed errors.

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
	registry:Arc<HostFunctionRegistry>,

	config:ExportConfig,
}

impl FunctionExportImpl {
	/// Create a new function export manager
	pub fn new(bridge:Arc<HostBridge>) -> Self {
		Self {
			registry:Arc::new(HostFunctionRegistry {
				functions:Arc::new(BBTreeMap::new()),
				bridge,
			}),

			config:ExportConfig::default(),
		}
	}

	/// Create with custom configuration
	pub fn with_config(bridge:Arc<HostBridge>, config:ExportConfig) -> Self {
		Self {
			registry:Arc::new(HostFunctionRegistry {
				functions:Arc::new(BBTreeMap::new()),
				bridge,
			}),

			config,
		}
	}

	/// Register a host function for export to WASM
	pub async fn register_function(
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
				name:name.to_string(),
				signature,
				callback:Some(callback),
				registered_at,
				stats:FunctionStats::default(),
			},
		);

		dev_log!("wasm", "Host function registered for WASM export: {}", name);

		Ok(())
	}

	/// Register multiple host functions
	pub async fn register_functions(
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

			self.register_function(&name, sig, callback).await?;
		}

		Ok(())
	}

	/// Export all registered functions to a WASMtime linker
	pub async fn export_to_linker<T>(
		&self,

		linker:&mut Linker<T>,
	) -> Result<()>
	where
		T: Send + 'static, {
		let mut Count = 0usize;

		let _ = self.registry.functions.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		dev_log!("wasm", "Exporting {} host functions to linker", Count);

		let Functions:Vec<(String, RegisteredHostFunction)> =
			self.registry.functions.range_cloned::<String, _>(..).collect();

		for (name, func) in &Functions {
			self.export_single_function(linker, name, func)?;
		}

		dev_log!("wasm", "All host functions exported to linker");

		Ok(())
	}

	/// Export a single function to the linker
	fn export_single_function<T>(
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

		// Create a wrapper function that handles stats and error handling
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
							serde_json::to_vec(i)
								.map(bytes::Bytes::from)
								.map_err(|e| {
									anyhow::anyhow!(
										"Serialization error: {}",
										e
									)
								})
						},
						wasmtime::Val::I64(i) => {
							serde_json::to_vec(i)
								.map(bytes::Bytes::from)
								.map_err(|e| {
									anyhow::anyhow!(
										"Serialization error: {}",
										e
									)
								})
						},
						wasmtime::Val::F32(f) => {
							serde_json::to_vec(f)
								.map(bytes::Bytes::from)
								.map_err(|e| {
									anyhow::anyhow!(
										"Serialization error: {}",
										e
									)
								})
						},
						wasmtime::Val::F64(f) => {
							serde_json::to_vec(f)
								.map(bytes::Bytes::from)
								.map_err(|e| {
									anyhow::anyhow!(
										"Serialization error: {}",
										e
									)
								})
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

					let ret_val = match result_val {
						serde_json::Value::Number(n) => {
							match n.as_i64() {
								Some(i) => wasmtime::Val::I32(i as i32),

								_ => {
									match n.as_f64() {
										Some(f) => wasmtime::Val::I64(f as i64),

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
					};

					Ok(vec![ret_val])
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

		// Define the function signature for WASMtime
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
					// Track function call for metrics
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

							return -1i32;
						},
					};

					// Call the registered callback
					let result = callback(vec![args_bytes]);

					match result {
						Ok(response_bytes) => {
							// Deserialize response
							let result_val:serde_json::Value =
								match serde_json::from_slice(&response_bytes) {
									Ok(v) => v,
									Err(_) => {
										dev_log!(
											"wasm",
											"warn: error deserializing \
											 response for function '{}'",
											func_name_for_logging
										);

										return -1i32;
									},
								};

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

	/// Convert our signature to WASMtime signature type
	fn wasmtime_signature_from_signature(
		&self,

		_sig:&FunctionSignature,
	) -> Result<wasmparser::FuncType> {
		// This is a placeholder - actual implementation depends on the exact
		// types In production, this would map ParamType and ReturnType
		// to WASMtime types
		Ok(wasmparser::FuncType::new([], []))
	}

	/// Get all registered function names
	pub async fn get_function_names(&self) -> Vec<String> {
		self.registry
			.functions
			.range_cloned::<String, _>(..)
			.map(|(Name, _)| Name)
			.collect()
	}

	/// Get function statistics
	pub async fn get_function_stats(&self, name:&str) -> Option<FunctionStats> {
		self.registry.functions.read(name, |_, f| f.stats.clone())
	}

	/// Unregister a function
	pub async fn unregister_function(&self, name:&str) -> Result<bool> {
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

	#[tokio::test]
	async fn test_function_export_creation() {
		let bridge = Arc::new(HostBridgeImpl::new());

		let export = FunctionExportImpl::new(bridge);

		assert_eq!(export.get_function_names().await.len(), 0);
	}

	#[tokio::test]
	async fn test_register_function() {
		let bridge = Arc::new(HostBridgeImpl::new());

		let export = FunctionExportImpl::new(bridge);

		let signature = FunctionSignature {
			name:"echo".to_string(),

			param_types:vec![ParamType::I32],

			return_type:Some(ReturnType::I32),

			is_async:false,
		};

		let callback = |args:Vec<bytes::Bytes>| {
			Ok(args.get(0).cloned().unwrap_or(bytes::Bytes::new()))
		};

		let result:anyhow::Result<()> =
			export.register_function("echo", signature, callback).await;

		assert!(result.is_ok());

		assert_eq!(export.get_function_names().await.len(), 1);
	}

	#[tokio::test]
	async fn test_unregister_function() {
		let bridge = Arc::new(HostBridgeImpl::new());

		let export = FunctionExportImpl::new(bridge);

		let signature = FunctionSignature {
			name:"test".to_string(),

			param_types:vec![ParamType::I32],

			return_type:Some(ReturnType::I32),

			is_async:false,
		};

		let callback = |_:Vec<bytes::Bytes>| Ok(bytes::Bytes::new());

		let _:anyhow::Result<()> =
			export.register_function("test", signature, callback).await;

		let result:bool = export.unregister_function("test").await.unwrap();

		assert!(result);

		assert_eq!(export.get_function_names().await.len(), 0);
	}

	#[test]
	fn test_export_config_default() {
		let config = ExportConfig::default();

		assert_eq!(config.auto_export, true);

		assert_eq!(config.max_functions, 1000);
	}

	#[test]
	fn test_function_stats_default() {
		let stats = FunctionStats::default();

		assert_eq!(stats.call_count, 0);

		assert_eq!(stats.error_count, 0);
	}
}
