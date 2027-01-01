//! # WASM::Bridge::EventDispatcher::Methods::Dispatch::DispatchToAll: Deliver one event to every registered guest
//!
//! ## Contract
//!
//! - Deliver one event to every registered guest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeEventDispatcher {
	/// Deliver one event to every registered guest.
	pub async fn DispatchToAll(
		&self,

		event: &str,

		payload: &serde_json::Value,
	) -> Vec<EventDispatchResult> {
		let mut Results = Vec::new();

		for extension_id in self.RegisteredExtensions() {
			match self.DispatchEvent(&extension_id, event, payload).await {
				Ok(result) => Results.push(result),

				Err(error) => {
					Results.push(EventDispatchResult {
						delivered: false,
						duration_ms: 0,
						error: Some(error.to_string()),
						event: event.to_string(),
						extension_id,
						handler: None,
						status: None,
					});
				},
			}
		}

		Results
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
