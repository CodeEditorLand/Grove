//! # WASM::Bridge::HostBridge: host function bridge and value marshalling
//!
//! ## Contract
//!
//! - `BridgeHostBridge`: registers synchronous and asynchronous host functions under a
//!   name, invokes them by name, and tracks async callback tokens.
//! - `Methods::Registration`: `RegisterHostFunction(name, signature, callback)`
//!   and `RegisterAsyncHostFunction(name, signature, callback)` store the
//!   callback and signature; inserting a duplicate name overwrites the entry
//!   (the sync registration logs a warning).
//! - `Methods::Invocation::CallHostFunction(function_name, args) ->
//!   BridgeResult<Bytes>`: calls the sync callback or awaits the async
//!   callback; refuses an unknown name or an entry with no callback
//!   (`FunctionNotFound`), and maps a callback error to `HostFunctionError`
//!   (mechanism: `Result`).
//! - `Methods::Invocation::SendToWASM` refuses a closed channel
//!   (`BridgeClosed`); `Methods::Callback::GetCallback` removes and returns the
//!   callback for a token; `Methods::Registration::Clear` drops all functions
//!   and async callbacks.
//! - `Methods::Registration::SnapshotSyncFunctions() -> Vec<(String,
//!   FunctionSignature, HostFunctionCallback)>`: returns the synchronous
//!   registrations so another registry can export them to a Wasmtime linker.
//! - `Codec`: `SerializeToBytes`, `DeserializeFromBytes`, `MarshalArgs`,
//!   `MarshalArgsWithGuest`, `UnmarshalStringFromGuest` and `UnmarshalReturn`
//!   convert between JSON, `Bytes` and `wasmtime::Val`; they refuse invalid
//!   JSON or unsupported value types (mechanism: `Result`).
//! - `Codec::MarshalArgsWithGuest(args, context) -> Result<Vec<wasmtime::Val>>`
//!   marshals strings, arrays and objects as guest pointers to length-prefixed
//!   UTF-8 JSON buffers allocated through the guest's exported allocator; it
//!   needs a `GuestMemory::Contract::GuestMemoryContext::ContractGuestMemoryContext` (a `Caller` or
//!   a `StoreInstance`). `Codec::UnmarshalStringFromGuest(val, context)` reads
//!   a length-prefixed guest string back out.
//! - `Contract::Signature::ReturnType::SignatureReturnType::String` is the host-function
//!   string-return ABI: the exported wrapper returns an `i32` pointer to a
//!   length-prefixed guest string.
//!
//! ## Limits
//!
//! - `Codec::MarshalArgs` (no guest memory) maps JSON integers to `I32`
//!   (truncating), booleans to `I32` `0`/`1`, floats to `F64` raw bits, and
//!   null to `I32(0)`; strings and structured values are refused with an error
//!   naming the JSON type and pointing at `MarshalArgsWithGuest`.
//! - `Codec::MarshalArgsWithGuest` maps one JSON argument to one `Val`; a
//!   string, array or object becomes an `I32` pointer to `[u32 LE
//!   length][bytes]` in guest memory, allocated through `__grove_alloc` and
//!   written through `memory`. Null still maps to `I32(0)`. The guest owns the
//!   returned buffer and may reclaim it with its own free routine.
//! - `Methods::Invocation::ReceiveFromWASM` returns `None` once every
//!   `wasm_to_host_tx` clone is dropped; `Methods::Invocation::SendFromWASM`
//!   pushes into that queue for the host side.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Codec`: the JSON/`Bytes`/`wasmtime::Val` codecs.
//! - `Contract`: `Callback`, `Error`, `Function`, `Message`, `Signature`.
//! - `Default`: the `Default` impl.
//! - `Methods`: `Callback`, `Construction`, `Invocation`, `Registration`.
//! - `Test`: the host bridge tests.

pub mod Codec;

pub mod Contract;

pub mod Default;

pub mod Methods;

#[cfg(test)]
mod Test;

/// Host Bridge for WASM communication
#[derive(Debug)]
pub struct BridgeHostBridge {

	/// Registry of host functions exported to WASM
	pub(in crate::WASM::Bridge::HostBridge) host_functions:
		Arc<BBTreeMap<String, HostFunction>>,

	/// Channel for receiving messages from WASM
	pub(in crate::WASM::Bridge::HostBridge) wasm_to_host_rx:
		Arc<tokio::sync::Mutex<mpsc::UnboundedReceiver<WASMMessage>>>,

	/// Channel for sending messages from WASM to the host
	pub(in crate::WASM::Bridge::HostBridge) wasm_to_host_tx:
		mpsc::UnboundedSender<WASMMessage>,

	/// Channel for sending messages to WASM
	pub(in crate::WASM::Bridge::HostBridge) host_to_wasm_tx:
		mpsc::UnboundedSender<WASMMessage>,

	/// Channel for receiving messages addressed to WASM
	pub(in crate::WASM::Bridge::HostBridge) host_to_wasm_rx:
		Arc<tokio::sync::Mutex<mpsc::UnboundedReceiver<WASMMessage>>>,

	/// Pending async response receivers, keyed by callback token
	pub(in crate::WASM::Bridge::HostBridge) async_receivers: Arc<
		tokio::sync::Mutex<BBTreeMap<u64, oneshot::Receiver<HostResponse>>>,

	>,

	/// Active async callbacks
	pub(in crate::WASM::Bridge::HostBridge) async_callbacks:
		Arc<BBTreeMap<u64, AsyncCallback>>,

	/// Next callback token
	pub(in crate::WASM::Bridge::HostBridge) next_callback_token:
		Arc<std::sync::atomic::AtomicU64>,
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use anyhow::Result;

use bytes::Bytes;

use serde::{Serialize, de::DeserializeOwned};

use tokio::sync::{mpsc, oneshot};

use wasmtime::{Caller, Extern, Func, Linker, Store};

use crate::{
	WASM::Bridge::{
		GuestMemory::{
			Constants::{
				DefaultAllocatorExport::Const as DefaultAllocatorExport,
				DefaultMemoryExport::Const as DefaultMemoryExport,
			},
			Contract::GuestMemoryContext::ContractGuestMemoryContext as GuestMemoryContext,
		},
		HostBridge::Contract::{
			Callback::AsyncCallback::CallbackAsyncCallback as AsyncCallback,
			Function::ContractFunction as HostFunction,
			Message::{
				HostResponse::MessageHostResponse as HostResponse,
				WASMMessage::MessageWASMMessage as WASMMessage,
			},
		},
	},
	dev_log,
};
