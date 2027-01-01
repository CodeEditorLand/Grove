//! # WASM::Bridge::EventDispatcher: host events and provider callbacks into guests
//!
//! ## Contract
//!
//! - `BridgeEventDispatcher`: owns the live `WASMInstance`s of activated
//!   extensions, keyed by extension id.
//!   `Methods::Registry::RegisterGuest(extension_id, guest)` stores or replaces
//!   one; `UnregisterGuest(extension_id)` drops it; `RegisteredExtensions()`
//!   lists the registered ids.
//! - `Methods::Dispatch::DispatchEvent(extension_id, event, payload) ->
//!   Result<EventDispatchResult>` writes the event name and JSON payload into
//!   guest memory through the guest's `__grove_alloc`/`memory` exports and
//!   calls the guest's `on_event` export as `(event_ptr: i32, event_len: i32,
//!   payload_ptr: i32, payload_len: i32) -> i32`. A missing `on_event` export
//!   is reported as `delivered: false` with no error; a trap is reported in
//!   `error`.
//! - `Methods::Dispatch::DispatchToAll(event, payload)` dispatches to every
//!   registered guest.
//! - `Methods::Provider::CallGuest(extension_id, request) ->
//!   Result<Option<Value>>` calls the guest's `on_request` export as
//!   `(request_ptr: i32, request_len: i32) -> i64`, where the i64 packs the
//!   response pointer in its high 32 bits and the response length in its low 32
//!   bits; `0` means "no response". `CallProvider(extension_id, provider, id,
//!   callback, args)` wraps a provider callback request in that envelope.
//! - `MUST` run guest calls on a blocking thread (`spawn_blocking`) so a
//!   long-running guest does not occupy a reactor worker, and `MUST` free
//!   buffers through `__grove_free(ptr, size)` when the guest exports it.
//! - Refuses a guest whose allocator/memory export is missing, a response
//!   pointer/length that does not fit `MaxTransferBytes`, and invalid JSON
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Event delivery is fire-and-forget: the guest's `i32` status is recorded in
//!   `EventDispatchResult::status`, not acted on.
//! - A guest that exports neither `on_event` nor `on_request` still registers;
//!   dispatch reports `delivered: false` and `CallGuest` returns `Ok(None)`.
//! - Provider callback invocation is host-driven; Mountain/Cocoon must route
//!   the callback to `CallProvider` for it to reach the guest.
//! - Buffers are allocated per dispatch; the guest is expected to copy data it
//!   keeps beyond the call.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Constants`: `DefaultEventExport`, `DefaultRequestExport`.
//! - `Default`: the `Default` impl.
//! - `EventDispatchResult`: the delivery outcome struct.
//! - `Methods`: `Construction`, `Dispatch`, `Provider`, `Registry`.

pub mod Constants;

pub mod Default;

pub mod EventDispatchResult;

pub mod Methods;

/// Dispatches host events and provider callbacks into live WASM guests.
pub struct BridgeEventDispatcher {
	/// Live guests keyed by extension id.
	pub(in crate::WASM::Bridge::EventDispatcher) guests:
		Arc<Mutex<BBTreeMap<String, Arc<Mutex<WASMInstance>>>>>,

	/// Guest export called for events.
	pub(in crate::WASM::Bridge::EventDispatcher) event_export: String,

	/// Guest export called for request/response callbacks.
	pub(in crate::WASM::Bridge::EventDispatcher) request_export: String,

	/// Guest allocator export.
	pub(in crate::WASM::Bridge::EventDispatcher) allocator_export: String,

	/// Guest optional free export.
	pub(in crate::WASM::Bridge::EventDispatcher) free_export: String,

	/// Guest memory export.
	pub(in crate::WASM::Bridge::EventDispatcher) memory_export: String,
}

use std::sync::{Arc, Mutex};

use anyhow::Result;
use bbtree::BBTreeMap;
use serde::{Deserialize, Serialize};
use wasmtime::{Instance, Val};

use crate::{
	WASM::{
		Bridge::GuestMemory::{
			Constants::{
				DefaultAllocatorExport::Const as DefaultAllocatorExport,
				DefaultFreeExport::Const as DefaultFreeExport,
				DefaultMemoryExport::Const as DefaultMemoryExport,
				MaxTransferBytes::Const as MaxTransferBytes,
			},
			Contract::GuestMemoryContext::ContractGuestMemoryContext as GuestMemoryContext,
			Store::StoreInstance::StoreStoreInstance as StoreInstance,
		},
		Engine::ModuleLoader::Contract::Instance::WASMInstance::InstanceWASMInstance as WASMInstance,
	},
	dev_log,
};
