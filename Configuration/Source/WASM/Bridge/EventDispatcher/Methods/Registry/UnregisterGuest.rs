//! # WASM::Bridge::EventDispatcher::Methods::Registry::UnregisterGuest: Remove the live guest for `extension_id`, dropping its store
//!
//! ## Contract
//!
//! - Remove the live guest for `extension_id`, dropping its store.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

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
}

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
		Bridge::{
			EventDispatcher::Struct,
			GuestMemory::{
				Constants::{
					DefaultAllocatorExport::Const as DefaultAllocatorExport,
					DefaultFreeExport::Const as DefaultFreeExport,
					DefaultMemoryExport::Const as DefaultMemoryExport,
					MaxTransferBytes::Const as MaxTransferBytes,
				},
				Contract::GuestMemoryContext::Trait as GuestMemoryContext,
				Store::StoreInstance::Struct as StoreInstance,
			},
		},
		Engine::ModuleLoader::Contract::Instance::WASMInstance::Struct as WASMInstance,
	},
	dev_log,
};
