//! # WASM::EventDispatcher: host events and provider callbacks into guests
//!
//! ## Contract
//!
//! - `GuestEventDispatcher` owns the live `WASMInstance`s of activated
//!   extensions, keyed by extension id. `RegisterGuest(extension_id, guest)`
//!   stores or replaces one; `UnregisterGuest(extension_id)` drops it;
//!   `RegisteredExtensions()` lists the registered ids.
//! - `DispatchEvent(extension_id, event, payload) ->
//!   Result<EventDispatchResult>` writes the event name and JSON payload into
//!   guest memory through the guest's `__grove_alloc`/`memory` exports and
//!   calls the guest's `on_event` export as `(event_ptr: i32, event_len: i32,
//!   payload_ptr: i32, payload_len: i32) -> i32`. A missing `on_event` export
//!   is reported as `delivered: false` with no error; a trap is reported in
//!   `error`.
//! - `DispatchToAll(event, payload)` dispatches to every registered guest.
//! - `CallGuest(extension_id, request) -> Result<Option<Value>>` calls the
//!   guest's `on_request` export as `(request_ptr: i32, request_len: i32) ->
//!   i64`, where the i64 packs the response pointer in its high 32 bits and the
//!   response length in its low 32 bits; `0` means "no response".
//!   `CallProvider(extension_id, provider, id, callback, args)` wraps a
//!   provider callback request in that envelope.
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

use std::{
	sync::{Arc, Mutex},
	time::Instant,
};

use anyhow::Result;
use bbtree::BBTreeMap;
use serde::{Deserialize, Serialize};
use wasmtime::{Instance, Val};

use crate::{
	WASM::{
		GuestMemory::{
			DefaultAllocatorExport,
			DefaultFreeExport,
			DefaultMemoryExport,
			GuestMemoryContext,
			MaxTransferBytes,
			StoreInstance,
		},
		ModuleLoader::WASMInstance,
	},
	dev_log,
};

/// Default export name for host-to-guest event notifications.
pub const DefaultEventExport:&str = "on_event";

/// Default export name for host-to-guest request/response callbacks.
pub const DefaultRequestExport:&str = "on_request";

/// Outcome of delivering one event to one guest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventDispatchResult {
	/// Extension the event was addressed to.
	pub extension_id:String,

	/// Event name that was delivered.
	pub event:String,

	/// Whether the guest exported and ran the event handler.
	pub delivered:bool,

	/// Export name that handled the event, when one existed.
	pub handler:Option<String>,

	/// Value the guest's `on_event` returned, when it returned `i32`.
	pub status:Option<i32>,

	/// Error message when the handler existed but failed.
	pub error:Option<String>,

	/// Wall-clock time spent inside the guest call.
	pub duration_ms:u64,
}

/// Dispatches host events and provider callbacks into live WASM guests.
pub struct GuestEventDispatcher {
	/// Live guests keyed by extension id.
	guests:Arc<Mutex<BBTreeMap<String, Arc<Mutex<WASMInstance>>>>>,

	/// Guest export called for events.
	event_export:String,

	/// Guest export called for request/response callbacks.
	request_export:String,

	/// Guest allocator export.
	allocator_export:String,

	/// Guest optional free export.
	free_export:String,

	/// Guest memory export.
	memory_export:String,
}

impl GuestEventDispatcher {
	/// Create a dispatcher with the default export names.
	pub fn new() -> Self {
		Self {
			allocator_export:DefaultAllocatorExport.to_string(),

			event_export:DefaultEventExport.to_string(),

			free_export:DefaultFreeExport.to_string(),

			guests:Arc::new(Mutex::new(BBTreeMap::new())),

			memory_export:DefaultMemoryExport.to_string(),

			request_export:DefaultRequestExport.to_string(),
		}
	}

	/// Create a dispatcher with custom event/request export names.
	pub fn WithExports(event_export:&str, request_export:&str) -> Self {
		let mut dispatcher = Self::new();

		dispatcher.event_export = event_export.to_string();

		dispatcher.request_export = request_export.to_string();

		dispatcher
	}

	/// Register (or replace) the live guest for `extension_id`.
	pub fn RegisterGuest(&self, extension_id:&str, guest:WASMInstance) {
		let Ok(mut Guests) = self.guests.lock() else {
			dev_log!("wasm", "warn: guest registry lock poisoned");

			return;
		};

		let _ = Guests
			.insert(extension_id.to_string(), Arc::new(Mutex::new(guest)));

		dev_log!(
			"wasm",
			"Registered live WASM guest for extension {}",
			extension_id
		);
	}

	/// Remove the live guest for `extension_id`, dropping its store.
	pub fn UnregisterGuest(&self, extension_id:&str) -> bool {
		let removed = match self.guests.lock() {
			Ok(mut Guests) => Guests.remove(extension_id).is_some(),

			Err(_) => false,
		};

		if removed {
			dev_log!(
				"wasm",
				"Unregistered live WASM guest for extension {}",
				extension_id
			);
		}

		removed
	}

	/// List extension ids with a live guest.
	pub fn RegisteredExtensions(&self) -> Vec<String> {
		let mut Ids = Vec::new();

		if let Ok(Guests) = self.guests.lock() {
			let _ = Guests.scan::<String, ()>(.., |Id, _| {
				Ids.push(Id.clone());

				std::ops::ControlFlow::Continue(())
			});
		}

		Ids
	}

	/// Look up the live guest handle for `extension_id`.
	fn Guest(&self, extension_id:&str) -> Option<Arc<Mutex<WASMInstance>>> {
		self.guests
			.lock()
			.ok()
			.and_then(|Guests| Guests.get_cloned(extension_id))
	}

	/// Deliver one event notification to one guest.
	///
	/// # Errors
	///
	/// Returns an error when no guest is registered for `extension_id`, the
	/// guest has no allocator/memory export, or the payload cannot be
	/// serialized.
	pub async fn DispatchEvent(
		&self,

		extension_id:&str,

		event:&str,

		payload:&serde_json::Value,
	) -> Result<EventDispatchResult> {
		let guest = self.Guest(extension_id).ok_or_else(|| {
			anyhow::anyhow!(
				"No active WASM guest for extension '{}'",
				extension_id
			)
		})?;

		let event_export = self.event_export.clone();

		let allocator_export = self.allocator_export.clone();

		let free_export = self.free_export.clone();

		let memory_export = self.memory_export.clone();

		let extension_id = extension_id.to_string();

		let event = event.to_string();

		let payload_json = serde_json::to_vec(payload)?;

		let start = Instant::now();

		let mut result = tokio::task::spawn_blocking(
			move || -> Result<EventDispatchResult> {
				let mut guest = guest.lock().map_err(|_| {
					anyhow::anyhow!(
						"guest lock poisoned for extension {}",
						extension_id
					)
				})?;

				let WASMInstance { instance, store, .. } = &mut *guest;

				let instance:&Instance = instance;

				let Some(handler) =
					instance.get_func(&mut *store, &event_export)
				else {
					return Ok(EventDispatchResult {
						delivered:false,
						duration_ms:0,
						error:None,
						event:event.clone(),
						extension_id:extension_id.clone(),
						handler:None,
						status:None,
					});
				};

				let event_bytes = event.as_bytes();

				let event_len =
					u32::try_from(event_bytes.len()).map_err(|_| {
						anyhow::anyhow!("event name exceeds the u32 ABI")
					})?;

				let payload_len =
					u32::try_from(payload_json.len()).map_err(|_| {
						anyhow::anyhow!("event payload exceeds the u32 ABI")
					})?;

				let (event_ptr, payload_ptr) = {
					let mut context = StoreInstance::new(&mut *store, instance);

					let event_ptr = context.AllocateAndWrite(
						&allocator_export,
						&memory_export,
						event_bytes,
					)?;

					let payload_ptr = context.AllocateAndWrite(
						&allocator_export,
						&memory_export,
						&payload_json,
					)?;

					(event_ptr, payload_ptr)
				};

				let mut results = [Val::I32(0)];

				let call_result = handler.call(
					&mut *store,
					&[
						Val::I32(event_ptr as i32),
						Val::I32(event_len as i32),
						Val::I32(payload_ptr as i32),
						Val::I32(payload_len as i32),
					],
					&mut results,
				);

				// Reclaim the two host-allocated buffers when the guest exports
				// a free routine. Failure to free is logged but does not hide
				// the call outcome.
				if let Some(free_func) =
					instance.get_func(&mut *store, &free_export)
				{
					let mut ignored = [Val::I32(0)];

					let _ = free_func.call(
						&mut *store,
						&[
							Val::I32(event_ptr as i32),
							Val::I32(event_len as i32),
						],
						&mut ignored,
					);

					let _ = free_func.call(
						&mut *store,
						&[
							Val::I32(payload_ptr as i32),
							Val::I32(payload_len as i32),
						],
						&mut ignored,
					);
				}

				match call_result {
					Ok(()) => {
						let status = match results[0] {
							Val::I32(status) => Some(status),

							_ => None,
						};

						Ok(EventDispatchResult {
							delivered:true,
							duration_ms:0,
							error:None,
							event:event.clone(),
							extension_id:extension_id.clone(),
							handler:Some(event_export.clone()),
							status,
						})
					},

					Err(error) => {
						dev_log!(
							"wasm",
							"warn: event '{}' handler '{}' trapped for {}: {}",
							event,
							event_export,
							extension_id,
							error
						);

						Ok(EventDispatchResult {
							delivered:false,
							duration_ms:0,
							error:Some(error.to_string()),
							event:event.clone(),
							extension_id:extension_id.clone(),
							handler:Some(event_export.clone()),
							status:None,
						})
					},
				}
			},
		)
		.await
		.map_err(|error| {
			anyhow::anyhow!("event dispatch task did not complete: {}", error)
		})??;

		result.duration_ms = start.elapsed().as_millis() as u64;

		Ok(result)
	}

	/// Deliver one event to every registered guest.
	pub async fn DispatchToAll(
		&self,

		event:&str,

		payload:&serde_json::Value,
	) -> Vec<EventDispatchResult> {
		let mut Results = Vec::new();

		for extension_id in self.RegisteredExtensions() {
			match self.DispatchEvent(&extension_id, event, payload).await {
				Ok(result) => Results.push(result),

				Err(error) => {
					Results.push(EventDispatchResult {
						delivered:false,
						duration_ms:0,
						error:Some(error.to_string()),
						event:event.to_string(),
						extension_id,
						handler:None,
						status:None,
					});
				},
			}
		}

		Results
	}

	/// Call a guest's request/response callback.
	///
	/// The request is written as JSON into guest memory and `on_request` is
	/// called with `(request_ptr: i32, request_len: i32)`. The returned `i64`
	/// packs the response pointer in its high 32 bits and the response length
	/// in its low 32 bits; `0` means the guest produced no response.
	///
	/// # Errors
	///
	/// Returns an error when no guest is registered, the guest has no
	/// allocator/memory export, the response read fails, or the response is
	/// not valid JSON.
	pub async fn CallGuest(
		&self,

		extension_id:&str,

		request:&serde_json::Value,
	) -> Result<Option<serde_json::Value>> {
		let guest = self.Guest(extension_id).ok_or_else(|| {
			anyhow::anyhow!(
				"No active WASM guest for extension '{}'",
				extension_id
			)
		})?;

		let request_export = self.request_export.clone();

		let allocator_export = self.allocator_export.clone();

		let free_export = self.free_export.clone();

		let memory_export = self.memory_export.clone();

		let extension_id = extension_id.to_string();

		let request_json = serde_json::to_vec(request)?;

		tokio::task::spawn_blocking(
			move || -> Result<Option<serde_json::Value>> {
				let mut guest = guest.lock().map_err(|_| {
					anyhow::anyhow!(
						"guest lock poisoned for extension {}",
						extension_id
					)
				})?;

				let WASMInstance { instance, store, .. } = &mut *guest;

				let instance:&Instance = instance;

				let Some(handler) =
					instance.get_func(&mut *store, &request_export)
				else {
					return Ok(None);
				};

				let request_len =
					u32::try_from(request_json.len()).map_err(|_| {
						anyhow::anyhow!("request exceeds the u32 ABI")
					})?;

				let request_ptr = {
					let mut context = StoreInstance::new(&mut *store, instance);

					context.AllocateAndWrite(
						&allocator_export,
						&memory_export,
						&request_json,
					)?
				};

				let mut results = [Val::I64(0)];

				let call_result = handler.call(
					&mut *store,
					&[
						Val::I32(request_ptr as i32),
						Val::I32(request_len as i32),
					],
					&mut results,
				);

				let response = match call_result {
					Ok(()) => {
						let packed = match results[0] {
							Val::I64(value) => value as u64,

							Val::I32(value) if value >= 0 => value as u64,

							_ => 0,
						};

						let response_ptr = (packed >> 32) as u32;

						let response_len = (packed & 0xFFFF_FFFF) as u32;

						if response_ptr == 0 || response_len == 0 {
							Ok(None)
						} else {
							if response_len > MaxTransferBytes {
								return Err(anyhow::anyhow!(
									"guest response length {} exceeds the {} \
								 byte ceiling",
									response_len,
									MaxTransferBytes
								));
							}

							let response_bytes = {
								let mut context =
									StoreInstance::new(&mut *store, instance);

								context.ReadBytes(
									&memory_export,
									response_ptr,
									response_len,
								)?
							};

							let value:serde_json::Value =
								serde_json::from_slice(&response_bytes)
									.map_err(|error| {
										anyhow::anyhow!(
											"guest response is not valid JSON: {}",
											error
										)
									})?;

							if let Some(free_func) =
								instance.get_func(&mut *store, &free_export)
							{
								let mut ignored = [Val::I32(0)];

								let _ = free_func.call(
									&mut *store,
									&[
										Val::I32(response_ptr as i32),
										Val::I32(response_len as i32),
									],
									&mut ignored,
								);
							}

							Ok(Some(value))
						}
					},

					Err(error) => {
						dev_log!(
							"wasm",
							"warn: request handler '{}' trapped for {}: {}",
							request_export,
							extension_id,
							error
						);

						Err(anyhow::anyhow!(
							"guest request handler '{}' trapped: {}",
							request_export,
							error
						))
					},
				};

				if let Some(free_func) =
					instance.get_func(&mut *store, &free_export)
				{
					let mut ignored = [Val::I32(0)];

					let _ = free_func.call(
						&mut *store,
						&[
							Val::I32(request_ptr as i32),
							Val::I32(request_len as i32),
						],
						&mut ignored,
					);
				}

				response
			},
		)
		.await
		.map_err(|error| {
			anyhow::anyhow!("guest request task did not complete: {}", error)
		})?
	}

	/// Invoke a provider callback registered by an extension.
	///
	/// The request envelope is `{ "kind": "provider", "provider", "id",
	/// "callback", "args" }` and is sent through [`Self::CallGuest`].
	///
	/// # Errors
	///
	/// Returns the errors of [`Self::CallGuest`].
	pub async fn CallProvider(
		&self,

		extension_id:&str,

		provider:&str,

		id:&str,

		callback:&str,

		args:serde_json::Value,
	) -> Result<Option<serde_json::Value>> {
		let request = serde_json::json!({
			"args": args,
			"callback": callback,
			"id": id,
			"kind": "provider",
			"provider": provider,
		});

		self.CallGuest(extension_id, &request).await
	}
}

impl Default for GuestEventDispatcher {
	fn default() -> Self { Self::new() }
}
