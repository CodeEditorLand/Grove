//! # WASM::Bridge::EventDispatcher::Methods::Provider::CallGuest: Call a guest's request/response callback
//!
//! ## Contract
//!
//! - Call a guest's request/response callback.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeEventDispatcher {

	/// Call a guest's request/response callback.
	///
	/// The request is serialised as JSON straight into guest memory and
	/// `on_request` is called with `(request_ptr: i32, request_len: i32)`. The
	/// returned `i64` packs the response pointer in its high 32 bits and the
	/// response length in its low 32 bits; `0` means the guest produced no
	/// response. `request` is any `Serialize` value (typically a borrowed
	/// envelope or a `Value`), serialised once with no intermediate `Value`.
	///
	/// # Errors
	///
	/// Returns an error when no guest is registered, the guest has no
	/// allocator/memory export, the response read fails, or the response is
	/// not valid JSON.
	pub async fn CallGuest<R:Serialize + ?Sized>(
		&self,

		extension_id:&str,

		request:&R,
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

		Hosted::Execution::Spawn::Blocking(
			Hosted::Execution::Lane::ExecutionLane::Background,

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
							// Read and parse before freeing, and free the guest
							// buffer on every path (oversized, unreadable or
							// invalid JSON included) so a failed callback does
							// not leak guest memory.
							let parsed:Result<Option<serde_json::Value>> =
								(|| {
									if response_len > MaxTransferBytes {
										return Err(anyhow::anyhow!(
											"guest response length {} exceeds \
											 the {} byte ceiling",
											response_len,

											MaxTransferBytes
										));
									}

									let response_bytes = {
										let mut context = StoreInstance::new(
											&mut *store,

											instance,
										);

										context.ReadBytes(
											&memory_export,

											response_ptr,

											response_len,
										)?
									};

									Ok(Some({
										let Eliminated:serde_json::Value =
											serde_json::from_slice(
												&response_bytes,
											)
											.map_err(|error| {
												anyhow::anyhow!(
													"guest response is not valid JSON: {}",

													error
												)
											})?;

										Eliminated
									}))
								})();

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

							parsed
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

				// Always release the request buffer, including when the
				// response could not be read or parsed.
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
		.await
		.map_err(|error| {
			anyhow::anyhow!("guest request task did not complete: {}", error)
		})?
	}
}

use std::sync::{Arc, Mutex};

use anyhow::Result;

use serde::{Deserialize, Serialize};

use wasmtime::{Instance, Val};

use crate::{
	WASM::{
		Bridge::{
			EventDispatcher::BridgeEventDispatcher,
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
