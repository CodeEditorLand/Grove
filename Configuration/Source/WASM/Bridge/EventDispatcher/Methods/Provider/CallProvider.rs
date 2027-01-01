//! # WASM::Bridge::EventDispatcher::Methods::Provider::CallProvider: Invoke a provider callback registered by an extension
//!
//! ## Contract
//!
//! - Invoke a provider callback registered by an extension.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeEventDispatcher {
	/// Invoke a provider callback registered by an extension.
	///
	/// The request envelope is `{ "args", "callback", "id", "kind":
	/// "provider", "provider" }` and is sent through [`Self::CallGuest`]. The
	/// envelope borrows `args` and the caller's strings and is serialised once
	/// by `CallGuest`, so a provider call allocates no intermediate `Value`
	/// tree, no key strings and no deep clone of `args`.
	///
	/// # Errors
	///
	/// Returns the errors of [`Self::CallGuest`].
	pub async fn CallProvider(
		&self,

		extension_id: &str,

		provider: &str,

		id: &str,

		callback: &str,

		args: serde_json::Value,
	) -> Result<Option<serde_json::Value>> {
		let Request = RequestEnvelope {
			args: &args,

			callback,

			id,

			kind: "provider",

			provider,
		};

		self.CallGuest(extension_id, &Request).await
	}
}

/// Borrowed wire envelope for one provider callback request.
///
/// Field order matches the historical `json!` object byte for byte, so the
/// guest sees the same request text with one fewer full copy of `args`.
#[derive(Serialize)]
struct RequestEnvelope<'a> {
	args: &'a serde_json::Value,

	callback: &'a str,

	id: &'a str,

	kind: &'static str,

	provider: &'a str,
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
