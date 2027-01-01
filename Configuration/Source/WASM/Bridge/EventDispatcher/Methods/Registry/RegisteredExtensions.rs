//! # WASM::Bridge::EventDispatcher::Methods::Registry::RegisteredExtensions: List extension ids with a live guest
//!
//! ## Contract
//!
//! - List extension ids with a live guest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeEventDispatcher {

	/// List extension ids with a live guest.
	pub fn RegisteredExtensions(&self) -> Vec<String> {
		let mut IDs = Vec::new();

		if let Ok(Guests) = self.guests.lock() {
			let _ = Guests.scan::<String, ()>(.., |ID, _| {
				IDs.push(ID.clone());

				std::ops::ControlFlow::Continue(())
			});
		}

		IDs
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
