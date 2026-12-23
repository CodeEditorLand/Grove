//! # WASM::HostBridge: host function bridge and value marshalling
//!
//! ## Contract
//!
//! - `HostBridgeImpl`: registers synchronous and asynchronous host functions
//!   under a name, invokes them by name, and tracks async callback tokens.
//! - `RegisterHostFunction(name, signature, callback)` and
//!   `RegisterAsyncHostFunction(name, signature, callback)`: store the callback
//!   and signature; inserting a duplicate name overwrites the entry (the sync
//!   registration logs a warning).
//! - `CallHostFunction(function_name, args) -> BridgeResult<Bytes>`: calls the
//!   sync callback or awaits the async callback; refuses an unknown name or an
//!   entry with no callback (`FunctionNotFound`), and maps a callback error to
//!   `HostFunctionError` (mechanism: `Result`).
//! - `SendToWASM` refuses a closed channel (`BridgeClosed`); `GetCallback`
//!   removes and returns the callback for a token; `clear` drops all functions
//!   and async callbacks.
//! - `SnapshotSyncFunctions() -> Vec<(String, FunctionSignature,
//!   HostFunctionCallback)>`: returns the synchronous registrations so another
//!   registry can export them to a Wasmtime linker.
//! - `SerializeToBytes`, `DeserializeFromBytes`, `MarshalArgs` and
//!   `UnmarshalReturn` convert between JSON, `Bytes` and `wasmtime::Val`; they
//!   refuse invalid JSON or unsupported value types (mechanism: `Result`).
//! - `MarshalArgsWithGuest(args, context) -> Result<Vec<wasmtime::Val>>`
//!   marshals strings, arrays and objects as guest pointers to length-prefixed
//!   UTF-8 JSON buffers allocated through the guest's exported allocator; it
//!   needs a `GuestMemory::GuestMemoryContext` (a `Caller` or a
//!   `StoreInstance`). `UnmarshalStringFromGuest(val, context)` reads a
//!   length-prefixed guest string back out.
//! - `ReturnType::String` is the host-function string-return ABI: the exported
//!   wrapper returns an `i32` pointer to a length-prefixed guest string.
//!
//! ## Limits
//!
//! - `MarshalArgs` (no guest memory) maps JSON integers to `I32` (truncating),
//!   booleans to `I32` `0`/`1`, floats to `F64` raw bits, and null to `I32(0)`;
//!   strings and structured values are refused with an error naming the JSON
//!   type and pointing at `MarshalArgsWithGuest`.
//! - `MarshalArgsWithGuest` maps one JSON argument to one `Val`; a string,
//!   array or object becomes an `I32` pointer to `[u32 LE length][bytes]` in
//!   guest memory, allocated through `__grove_alloc` and written through
//!   `memory`. Null still maps to `I32(0)`. The guest owns the returned buffer
//!   and may reclaim it with its own free routine.
//! - `ReceiveFromWASM` returns `None` once every `wasm_to_host_tx` clone is
//!   dropped; `SendFromWASM` pushes into that queue for the host side.

use std::sync::Arc;

use bbtree::BBTreeMap;
use anyhow::Result;
use bytes::Bytes;
use serde::{Serialize, de::DeserializeOwned};
use tokio::sync::{mpsc, oneshot};
use wasmtime::{Caller, Extern, Func, Linker, Store};

use crate::{
	WASM::GuestMemory::{
		DefaultAllocatorExport,
		DefaultMemoryExport,
		GuestMemoryContext,
	},
	dev_log,
};

/// Host bridge error types
#[derive(Debug, thiserror::Error)]
pub enum BridgeError {
	/// Function not found error
	#[error("Function not found: {0}")]
	FunctionNotFound(String),

	/// Invalid function signature error
	#[error("Invalid function signature: {0}")]
	InvalidSignature(String),

	/// Serialization failed error
	#[error("Serialization failed: {0}")]
	SerializationError(String),

	/// Deserialization failed error
	#[error("Deserialization failed: {0}")]
	DeserializationError(String),

	/// Host function error
	#[error("Host function error: {0}")]
	HostFunctionError(String),

	/// Communication timeout error
	#[error("Communication timeout")]
	Timeout,

	/// Bridge closed error
	#[error("Bridge closed")]
	BridgeClosed,
}

/// Type-safe result for operations
pub type BridgeResult<T> = Result<T, BridgeError>;

/// Function signature information
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FunctionSignature {
	/// Function name
	pub name:String,

	/// Parameter types
	pub param_types:Vec<ParamType>,

	/// Return type
	pub return_type:Option<ReturnType>,

	/// Whether this is an async function
	pub is_async:bool,
}

/// Parameter types for WASM functions
#[derive(
	Debug, Clone, Copy, serde::Serialize, serde::Deserialize, PartialEq, Eq,
)]
pub enum ParamType {
	/// 32-bit signed integer parameter
	I32,

	/// 64-bit signed integer parameter
	I64,

	/// 32-bit floating point parameter
	F32,

	/// 64-bit floating point parameter
	F64,

	/// Pointer to memory. A `Ptr` immediately followed by a `Length` parameter
	/// forms one UTF-8 string argument for the exported host-function wrapper.
	Ptr,

	/// Length parameter following a pointer.
	Length,
}

/// Return types for WASM functions
#[derive(
	Debug, Clone, Copy, serde::Serialize, serde::Deserialize, PartialEq, Eq,
)]
pub enum ReturnType {
	/// 32-bit signed integer return type
	I32,

	/// 64-bit signed integer return type
	I64,

	/// 32-bit floating point return type
	F32,

	/// 64-bit floating point return type
	F64,

	/// UTF-8 string return type: the exported wrapper returns an `i32`
	/// pointer to a length-prefixed guest string allocated through the
	/// guest's `__grove_alloc` export.
	String,

	/// No return value (void)
	Void,
}

/// Message sent from WASM to host
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HostMessage {
	/// Message ID for correlation
	pub message_id:String,

	/// Function name to call
	pub function:String,

	/// Serialized arguments
	pub args:Vec<Bytes>,

	/// Callback token for async responses
	pub callback_token:Option<u64>,
}

/// Response sent from host to WASM
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HostResponse {
	/// Correlating message ID
	pub message_id:String,

	/// Success flag
	pub success:bool,

	/// Response data
	pub data:Option<Bytes>,

	/// Error message if failed
	pub error:Option<String>,
}

/// Callback for async function responses
#[derive(Clone)]
pub struct AsyncCallback {
	/// Sender for transmitting the response
	sender: Arc<
		tokio::sync::Mutex<Option<tokio::sync::oneshot::Sender<HostResponse>>>,
	>,

	/// Message ID for correlation
	message_id:String,
}

impl std::fmt::Debug for AsyncCallback {
	fn fmt(&self, f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.debug_struct("AsyncCallback")
			.field("message_id", &self.message_id)
			.finish()
	}
}

impl AsyncCallback {
	/// Send response through the callback
	///
	/// # Errors
	///
	/// Returns `BridgeClosed` when the response sender was already taken or
	/// its receiver has been dropped.
	pub async fn send(self, response:HostResponse) -> Result<()> {
		let mut sender_opt = self.sender.lock().await;

		match sender_opt.take() {
			Some(sender) => {
				sender.send(response).map_err(|_| BridgeError::BridgeClosed)?;

				Ok(())
			},

			None => Err(BridgeError::BridgeClosed.into()),
		}
	}
}

/// Message from host to WASM
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WASMMessage {
	/// Target function in WASM
	pub function:String,

	/// Arguments
	pub args:Vec<Bytes>,
}

/// Host function callback type
pub type HostFunctionCallback = fn(Vec<Bytes>) -> Result<Bytes>;

/// Async host function callback type
pub type AsyncHostFunctionCallback = fn(
	Vec<Bytes>,
) -> Box<
	dyn std::future::Future<Output = Result<Bytes>> + Send + Unpin,
>;

/// Host function definition
#[derive(Debug)]
pub struct HostFunction {
	/// Function name
	pub name:String,

	/// Function signature
	pub signature:FunctionSignature,

	/// Synchronous callback - not serializable (skip serde derive)
	pub callback:Option<HostFunctionCallback>,

	/// Async callback - not serializable (skip serde derive)
	pub async_callback:Option<AsyncHostFunctionCallback>,
}

/// Host Bridge for WASM communication
#[derive(Debug)]
pub struct HostBridgeImpl {
	/// Registry of host functions exported to WASM
	host_functions:Arc<BBTreeMap<String, HostFunction>>,

	/// Channel for receiving messages from WASM
	wasm_to_host_rx:
		Arc<tokio::sync::Mutex<mpsc::UnboundedReceiver<WASMMessage>>>,

	/// Channel for sending messages from WASM to the host
	wasm_to_host_tx:mpsc::UnboundedSender<WASMMessage>,

	/// Channel for sending messages to WASM
	host_to_wasm_tx:mpsc::UnboundedSender<WASMMessage>,

	/// Channel for receiving messages addressed to WASM
	host_to_wasm_rx:
		Arc<tokio::sync::Mutex<mpsc::UnboundedReceiver<WASMMessage>>>,

	/// Pending async response receivers, keyed by callback token
	async_receivers: Arc<
		tokio::sync::Mutex<BBTreeMap<u64, oneshot::Receiver<HostResponse>>>,
	>,

	/// Active async callbacks
	async_callbacks:Arc<BBTreeMap<u64, AsyncCallback>>,

	/// Next callback token
	next_callback_token:Arc<std::sync::atomic::AtomicU64>,
}

impl HostBridgeImpl {
	/// Create a new host bridge
	pub fn new() -> Self {
		let (wasm_to_host_tx, wasm_to_host_rx) = mpsc::unbounded_channel();

		let (host_to_wasm_tx, host_to_wasm_rx) = mpsc::unbounded_channel();

		// Both ends of each channel stay alive for the bridge's lifetime: the
		// host-to-WASM receiver is retained here (and drained by
		// `ReceiveToWASM`), and the WASM-to-host sender is retained so
		// `SendFromWASM` can push messages the host reads through
		// `ReceiveFromWASM`.
		Self {
			async_callbacks:Arc::new(BBTreeMap::new()),

			async_receivers:Arc::new(tokio::sync::Mutex::new(BBTreeMap::new())),

			host_functions:Arc::new(BBTreeMap::new()),

			host_to_wasm_rx:Arc::new(tokio::sync::Mutex::new(host_to_wasm_rx)),

			host_to_wasm_tx,

			next_callback_token:Arc::new(std::sync::atomic::AtomicU64::new(0)),

			wasm_to_host_rx:Arc::new(tokio::sync::Mutex::new(wasm_to_host_rx)),

			wasm_to_host_tx,
		}
	}

	/// Register a host function to be exported to WASM
	pub async fn RegisterHostFunction(
		&self,

		name:&str,

		signature:FunctionSignature,

		callback:HostFunctionCallback,
	) -> BridgeResult<()> {
		dev_log!("wasm", "Registering host function: {}", name);

		if self.host_functions.contains_key(name) {
			dev_log!(
				"wasm",
				"warn: host function already registered: {}",
				name
			);
		}

		let _ = self.host_functions.insert(
			name.to_string(),
			HostFunction {
				async_callback:None,
				callback:Some(callback),
				name:name.to_string(),
				signature,
			},
		);

		dev_log!("wasm", "Host function registered successfully: {}", name);

		Ok(())
	}

	/// Register an async host function
	pub async fn RegisterAsyncHostFunction(
		&self,

		name:&str,

		signature:FunctionSignature,

		callback:AsyncHostFunctionCallback,
	) -> BridgeResult<()> {
		dev_log!("wasm", "Registering async host function: {}", name);

		let _ = self.host_functions.insert(
			name.to_string(),
			HostFunction {
				async_callback:Some(callback),
				callback:None,
				name:name.to_string(),
				signature,
			},
		);

		dev_log!(
			"wasm",
			"Async host function registered successfully: {}",
			name
		);

		Ok(())
	}

	/// Call a host function from WASM
	pub async fn CallHostFunction(
		&self,

		function_name:&str,

		args:Vec<Bytes>,
	) -> BridgeResult<Bytes> {
		dev_log!("wasm", "Calling host function: {}", function_name);

		let Callbacks = self
			.host_functions
			.read(function_name, |_, func| (func.callback, func.async_callback))
			.ok_or_else(|| {
				BridgeError::FunctionNotFound(function_name.to_string())
			})?;

		match Callbacks.0 {
			Some(callback) => {
				// Synchronous call
				let result = callback(args).map_err(|e| {
					BridgeError::HostFunctionError(format!(
						"{}: {}",
						function_name, e
					))
				})?;

				dev_log!(
					"wasm",
					"Host function call completed: {}",
					function_name
				);

				Ok(result)
			},

			_ => {
				match Callbacks.1 {
					Some(async_callback) => {
						// Async call
						let future = async_callback(args);

						dev_log!(
							"wasm",
							"Async host function call completed: {}",
							function_name
						);

						Ok(future.await.map_err(|e| {
							BridgeError::HostFunctionError(format!(
								"{}: {}",
								function_name, e
							))
						})?)
					},

					_ => {
						Err(BridgeError::FunctionNotFound(format!(
							"No callback for function: {}",
							function_name
						)))
					},
				}
			},
		}
	}

	/// Send a message to WASM
	pub async fn SendToWASM(&self, message:WASMMessage) -> BridgeResult<()> {
		let function_name = message.function.clone();

		self.host_to_wasm_tx
			.send(message)
			.map_err(|_| BridgeError::BridgeClosed)?;

		dev_log!("wasm", "Message sent to WASM: {}", function_name);

		Ok(())
	}

	/// Receive a message from WASM (blocking)
	pub async fn ReceiveFromWASM(&mut self) -> Option<WASMMessage> {
		self.wasm_to_host_rx.lock().await.recv().await
	}

	/// Push a message from WASM into the host receiver queue
	pub fn SendFromWASM(&self, message:WASMMessage) -> BridgeResult<()> {
		self.wasm_to_host_tx
			.send(message)
			.map_err(|_| BridgeError::BridgeClosed)?;

		Ok(())
	}

	/// Receive the next message addressed to WASM
	pub async fn ReceiveToWASM(&self) -> Option<WASMMessage> {
		self.host_to_wasm_rx.lock().await.recv().await
	}

	/// Create async callback
	pub async fn CreateAsyncCallback(
		&self,

		message_id:String,
	) -> (AsyncCallback, u64) {
		let token = self
			.next_callback_token
			.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

		let (tx, rx) = oneshot::channel();

		// Create callback with Arc-wrapped sender
		let callback = AsyncCallback {
			message_id:message_id.clone(),

			sender:Arc::new(tokio::sync::Mutex::new(Some(tx))),
		};

		let _ = self.async_callbacks.insert(token, callback.clone());

		let _ = self.async_receivers.lock().await.insert(token, rx);

		(callback, token)
	}

	/// Await the response delivered through the callback with `token`
	///
	/// # Errors
	///
	/// Returns `BridgeClosed` when the token is unknown or the sender was
	/// dropped before a response arrived.
	pub async fn AwaitResponse(&self, token:u64) -> BridgeResult<HostResponse> {
		let Receiver = {
			let mut Receivers = self.async_receivers.lock().await;

			Receivers.remove(&token)
		};

		match Receiver {
			Some(rx) => rx.await.map_err(|_| BridgeError::BridgeClosed),

			None => Err(BridgeError::BridgeClosed),
		}
	}

	/// Get callback by token
	pub async fn GetCallback(&self, token:u64) -> Option<AsyncCallback> {
		self.async_callbacks.remove(&token)
	}

	/// Get all registered host functions
	pub async fn GetHostFunctions(&self) -> Vec<String> {
		let mut Names = Vec::new();

		let _ = self.host_functions.scan::<String, ()>(.., |Name, _| {
			Names.push(Name.clone());

			std::ops::ControlFlow::Continue(())
		});

		Names
	}

	/// Unregister a host function
	pub async fn UnregisterHostFunction(&self, name:&str) -> bool {
		let removed = self.host_functions.remove(name).is_some();

		if removed {
			dev_log!("wasm", "Host function unregistered: {}", name);
		}

		removed
	}

	/// Snapshot the synchronous host functions as `(name, signature, callback)`
	/// triples so another registry (such as `FunctionExportImpl`) can export
	/// them to a Wasmtime linker.
	pub fn SnapshotSyncFunctions(
		&self,
	) -> Vec<(String, FunctionSignature, HostFunctionCallback)> {
		let mut Out = Vec::new();

		let _ = self.host_functions.scan::<String, ()>(.., |Name, Func| {
			if let Some(Callback) = Func.callback {
				Out.push((Name.clone(), Func.signature.clone(), Callback));
			}

			std::ops::ControlFlow::Continue(())
		});

		Out
	}

	/// Clear all registered functions
	pub async fn clear(&self) {
		dev_log!("wasm", "Clearing all registered host functions");

		let mut Names:Vec<String> = Vec::new();

		let _ = self.host_functions.scan::<String, ()>(.., |Name, _| {
			Names.push(Name.clone());

			std::ops::ControlFlow::Continue(())
		});

		for Name in Names {
			self.host_functions.remove(&Name);
		}

		let mut Tokens:Vec<u64> = Vec::new();

		let _ = self.async_callbacks.scan::<u64, ()>(.., |Token, _| {
			Tokens.push(*Token);

			std::ops::ControlFlow::Continue(())
		});

		for Token in Tokens {
			self.async_callbacks.remove(&Token);
		}

		self.async_receivers.lock().await.clear();
	}
}

impl Default for HostBridgeImpl {
	fn default() -> Self { Self::new() }
}

/// Utility function to serialize data to Bytes
///
/// # Errors
///
/// Returns an error when JSON serialization fails.
pub fn SerializeToBytes<T:Serialize>(data:&T) -> Result<Bytes> {
	serde_json::to_vec(data)
		.map(Bytes::from)
		.map_err(|e| anyhow::anyhow!("Serialization error: {}", e))
}

/// Utility function to deserialize Bytes to data
///
/// # Errors
///
/// Returns an error when the bytes are not valid JSON for `T`.
pub fn DeserializeFromBytes<T:DeserializeOwned>(bytes:&Bytes) -> Result<T> {
	serde_json::from_slice(bytes)
		.map_err(|e| anyhow::anyhow!("Deserialization error: {}", e))
}

/// Marshal arguments for WASM function call
///
/// This variant has no guest memory to allocate into: it accepts numbers,
/// booleans and null, and refuses strings and structured values. Use
/// [`MarshalArgsWithGuest`] when a guest `Store`/`Caller` is available.
///
/// # Errors
///
/// Returns an error when an argument is not valid JSON, is a string or a
/// structured value, or is a number that cannot be represented.
pub fn MarshalArgs(args:Vec<Bytes>) -> Result<Vec<wasmtime::Val>> {
	args.iter()
		.map(|bytes| {
			match {
				let Eliminated:serde_json::Value =
					serde_json::from_slice(bytes)?;
				Eliminated
			} {
				serde_json::Value::Number(n) => {
					match n.as_i64() {
						Some(i) => Ok(wasmtime::Val::I32(i as i32)),

						None => {
							match n.as_f64() {
								Some(f) => Ok(wasmtime::Val::F64(f.to_bits())),

								None => {
									Err(anyhow::anyhow!("Invalid number value"))
								},
							}
						},
					}
				},

				serde_json::Value::Bool(B) => {
					Ok(wasmtime::Val::I32(if B { 1 } else { 0 }))
				},

				serde_json::Value::Null => Ok(wasmtime::Val::I32(0)),

				serde_json::Value::String(_) => {
					Err(anyhow::anyhow!(
						"Unsupported argument type string: MarshalArgs has no \
						 guest memory; use MarshalArgsWithGuest to allocate \
						 the string in the guest"
					))
				},

				Other => {
					Err(anyhow::anyhow!(
						"Unsupported argument type {}: MarshalArgs has no \
						 guest memory; use MarshalArgsWithGuest to allocate \
						 structured values in the guest",
						Other
					))
				},
			}
		})
		.collect()
}

/// Marshal arguments for a WASM call, allocating strings and structured
/// values in guest memory.
///
/// Each argument becomes one `wasmtime::Val`:
///
/// - JSON `null` becomes `I32(0)`.
/// - JSON booleans become `I32(0)`/`I32(1)`.
/// - JSON integers become `I32` (truncating), JSON floats become `F64` raw
///   bits, matching [`MarshalArgs`].
/// - JSON strings, arrays and objects are serialized to UTF-8 and written to
///   guest memory as `[u32 little-endian length][bytes]` through the guest's
///   `__grove_alloc` allocator export; the argument becomes an `I32` pointer to
///   that buffer.
///
/// # Errors
///
/// Returns an error when an argument is not valid JSON, the guest has no
/// allocator/memory export, the allocation fails, or the transfer exceeds
/// `GuestMemory::MaxTransferBytes`.
pub fn MarshalArgsWithGuest<C:GuestMemoryContext>(
	args:Vec<Bytes>,

	context:&mut C,
) -> Result<Vec<wasmtime::Val>> {
	args.iter()
		.map(|bytes| {
			let value:serde_json::Value = serde_json::from_slice(bytes)?;

			match value {
				serde_json::Value::Null => Ok(wasmtime::Val::I32(0)),

				serde_json::Value::Bool(B) => {
					Ok(wasmtime::Val::I32(if B { 1 } else { 0 }))
				},

				serde_json::Value::Number(n) => {
					match n.as_i64() {
						Some(i) => Ok(wasmtime::Val::I32(i as i32)),

						None => {
							match n.as_f64() {
								Some(f) => Ok(wasmtime::Val::F64(f.to_bits())),

								None => {
									Err(anyhow::anyhow!("Invalid number value"))
								},
							}
						},
					}
				},

				serde_json::Value::String(text) => {
					let pointer = context.AllocateLengthPrefixedString(
						DefaultAllocatorExport,
						DefaultMemoryExport,
						&text,
					)?;

					Ok(wasmtime::Val::I32(pointer as i32))
				},

				other => {
					let text = serde_json::to_string(&other)?;

					let pointer = context.AllocateLengthPrefixedString(
						DefaultAllocatorExport,
						DefaultMemoryExport,
						&text,
					)?;

					Ok(wasmtime::Val::I32(pointer as i32))
				},
			}
		})
		.collect()
}

/// Read a length-prefixed guest string from an `I32` return value.
///
/// # Errors
///
/// Returns an error when the value is not `I32`, the guest memory read fails,
/// or the bytes are not UTF-8.
pub fn UnmarshalStringFromGuest<C:GuestMemoryContext>(
	value:wasmtime::Val,

	context:&mut C,
) -> Result<String> {
	match value {
		wasmtime::Val::I32(pointer) if pointer >= 0 => {
			context
				.ReadLengthPrefixedString(DefaultMemoryExport, pointer as u32)
		},

		other => {
			Err(anyhow::anyhow!("Unsupported string return value {:?}", other))
		},
	}
}

/// Unmarshal return values from WASM function call
///
/// # Errors
///
/// Returns an error when the value is not one of `I32`, `I64`, `F32` or `F64`
/// or JSON serialization fails.
pub fn UnmarshalReturn(val:wasmtime::Val) -> Result<Bytes> {
	match val {
		wasmtime::Val::I32(i) => Ok(Bytes::from(serde_json::to_string(&i)?)),

		wasmtime::Val::I64(i) => Ok(Bytes::from(serde_json::to_string(&i)?)),

		wasmtime::Val::F32(f) => {
			Ok(Bytes::from(serde_json::to_string(&f32::from_bits(f))?))
		},

		wasmtime::Val::F64(f) => {
			Ok(Bytes::from(serde_json::to_string(&f64::from_bits(f))?))
		},

		_ => Err(anyhow::anyhow!("Unsupported return type")),
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	/// Asserts a `FunctionSignature` keeps its name and parameter list.
	#[test]
	fn test_function_signature_creation() {
		let signature = FunctionSignature {
			is_async:false,

			name:"test_func".to_string(),

			param_types:vec![ParamType::I32, ParamType::Ptr],

			return_type:Some(ReturnType::I32),
		};

		assert_eq!(signature.name, "test_func");

		assert_eq!(signature.param_types.len(), 2);
	}

	/// Asserts a fresh bridge has no registered host functions.
	#[tokio::test]
	async fn test_host_bridge_creation() {
		assert_eq!(HostBridgeImpl::new().GetHostFunctions().await.len(), 0);
	}

	/// Asserts registering a host function adds it to the registry.
	#[tokio::test]
	async fn test_register_host_function() {
		let bridge = HostBridgeImpl::new();

		assert!(
			bridge
				.RegisterHostFunction(
					"echo",
					FunctionSignature {
						is_async:false,

						name:"echo".to_string(),

						param_types:vec![ParamType::I32],

						return_type:Some(ReturnType::I32),
					},
					|args| Ok(args[0].clone())
				)
				.await
				.is_ok()
		);

		assert_eq!(bridge.GetHostFunctions().await.len(), 1);
	}

	/// Asserts serialization and deserialization round-trip a vector.
	#[test]
	fn test_serialize_deserialize() {
		let data = vec![1, 2, 3, 4, 5];

		let bytes = SerializeToBytes(&data).unwrap();

		let recovered:Vec<i32> = DeserializeFromBytes(&bytes).unwrap();

		assert_eq!(data, recovered);
	}

	/// Asserts `MarshalArgs` accepts JSON-encoded numbers.
	#[test]
	fn test_marshal_unmarshal() {
		// Test that marshaling works (we don't assert on exact type conversion)
		let marshaled = MarshalArgs(vec![
			SerializeToBytes(&42i32).unwrap(),
			SerializeToBytes(&3.14f64).unwrap(),
		]);

		assert!(marshaled.is_ok());
	}

	/// Asserts `MarshalArgs` maps booleans to `I32` 0/1, floats to `F64`
	/// and refuses a string naming its JSON type.
	#[test]
	fn test_marshal_bool_float_and_refusal() {
		let Marshaled = MarshalArgs(vec![
			SerializeToBytes(&true).unwrap(),
			SerializeToBytes(&false).unwrap(),
			SerializeToBytes(&1.5f64).unwrap(),
		])
		.unwrap();

		assert_eq!(Marshaled.len(), 3);

		assert!(matches!(Marshaled[0], wasmtime::Val::I32(1)));

		assert!(matches!(Marshaled[1], wasmtime::Val::I32(0)));

		match Marshaled[2] {
			wasmtime::Val::F64(Bits) => assert_eq!(f64::from_bits(Bits), 1.5),

			_ => panic!("expected F64"),
		}

		// UnmarshalReturn reads the raw bits back as a JSON float.
		let Back =
			UnmarshalReturn(wasmtime::Val::F64(1.5f64.to_bits())).unwrap();

		assert_eq!(serde_json::from_slice::<f64>(&Back).unwrap(), 1.5);

		let Refused = MarshalArgs(vec![SerializeToBytes(&"text").unwrap()]);

		assert!(Refused.is_err());

		assert!(Refused.unwrap_err().to_string().contains("string"));
	}

	/// Asserts a message sent to WASM is received on the WASM side.
	#[tokio::test]
	async fn test_send_to_wasm_roundtrip() {
		let bridge = HostBridgeImpl::new();

		bridge
			.SendToWASM(WASMMessage {
				args:vec![],
				function:"ping".to_string(),
			})
			.await
			.unwrap();

		assert_eq!(bridge.ReceiveToWASM().await.unwrap().function, "ping");
	}

	/// Asserts a message pushed from WASM is received by the host.
	#[tokio::test]
	async fn test_receive_from_wasm() {
		let mut bridge = HostBridgeImpl::new();

		bridge
			.SendFromWASM(WASMMessage {
				args:vec![],
				function:"pong".to_string(),
			})
			.unwrap();

		assert_eq!(bridge.ReceiveFromWASM().await.unwrap().function, "pong");
	}

	/// Asserts an async callback's response reaches the awaiting host.
	#[tokio::test]
	async fn test_async_callback_delivers_response() {
		let bridge = HostBridgeImpl::new();

		let (callback, token) =
			bridge.CreateAsyncCallback("m1".to_string()).await;

		let Sender = tokio::spawn(async move {
			callback
				.send(HostResponse {
					data:Some(Bytes::from_static(b"ok")),
					error:None,
					message_id:"m1".to_string(),
					success:true,
				})
				.await
				.unwrap();
		});

		let response = bridge.AwaitResponse(token).await.unwrap();

		Sender.await.unwrap();

		assert!(response.success);

		assert_eq!(response.data.unwrap(), Bytes::from_static(b"ok"));
	}
}
