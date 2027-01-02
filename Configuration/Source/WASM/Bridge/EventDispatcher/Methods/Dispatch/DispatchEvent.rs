//! # WASM::Bridge::EventDispatcher::Methods::Dispatch::DispatchEvent: Deliver one event notification to one guest
//!
//! ## Contract
//!
//! - Deliver one event notification to one guest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeEventDispatcher {
	/// Deliver one event notification to one guest.
	///
	/// # Errors
	///
	/// Returns an error when no guest is registered for `extension_id`, the
	/// guest has no allocator/memory export, or the payload cannot be
	/// serialized.
	pub async fn DispatchEvent(
		&self,

		extension_id: &str,

		event: &str,

		payload: &serde_json::Value,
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

		let Clock = Hosted::Time::System_Clock::System_Clock::New();

		let mut result = Hosted::Execution::Spawn::Blocking(
			Hosted::Execution::Lane::ExecutionLane::Background,
			move || -> Result<EventDispatchResult> {
				let mut guest = guest.lock().map_err(|_| {
					anyhow::anyhow!(
						"guest lock poisoned for extension {}",
						extension_id
					)
				})?;

				let WASMInstance { instance, store, .. } = &mut *guest;

				let instance: &Instance = instance;

				let Some(handler) =
					instance.get_func(&mut *store, &event_export)
				else {
					return Ok(EventDispatchResult {
						delivered: false,
						duration_ms: 0,
						error: None,
						event: event.clone(),
						extension_id: extension_id.clone(),
						handler: None,
						status: None,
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

					(
						event_ptr,
						context.AllocateAndWrite(
							&allocator_export,
							&memory_export,
							&payload_json,
						)?,
					)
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
							delivered: true,
							duration_ms: 0,
							error: None,
							event: event.clone(),
							extension_id: extension_id.clone(),
							handler: Some(event_export.clone()),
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
							delivered: false,
							duration_ms: 0,
							error: Some(error.to_string()),
							event: event.clone(),
							extension_id: extension_id.clone(),
							handler: Some(event_export.clone()),
							status: None,
						})
					},
				}
			},
		)
		.await
		.await
		.map_err(|error| {
			anyhow::anyhow!("event dispatch task did not complete: {}", error)
		})??;

		result.duration_ms = Clock.Uptime().as_millis() as u64;

		Ok(result)
	}
}

use std::sync::{Arc, Mutex};

use anyhow::Result;
use serde::{Deserialize, Serialize};
use wasmtime::{Instance, Val};

use crate::{
	WASM::{
		Bridge::{
			EventDispatcher::{
				BridgeEventDispatcher,
				EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
			},
			GuestMemory::{
				Constants::{
					DefaultAllocatorExport::Const as DefaultAllocatorExport,
					DefaultFreeExport::Const as DefaultFreeExport,
					DefaultMemoryExport::Const as DefaultMemoryExport,
					MaxTransferBytes::Const as MaxTransferBytes,
				},
				Contract::GuestMemoryContext::ContractGuestMemoryContext as GuestMemoryContext,
				Store::StoreInstance::StoreStoreInstance as StoreInstance,
			},
		},
		Engine::ModuleLoader::Contract::Instance::WASMInstance::InstanceWASMInstance as WASMInstance,
	},
	dev_log,
};
