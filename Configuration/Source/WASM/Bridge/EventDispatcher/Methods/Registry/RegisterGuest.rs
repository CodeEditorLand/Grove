//! # WASM::Bridge::EventDispatcher::Methods::Registry::RegisterGuest: Register (or replace) the live guest for `extension_id`
//!
//! ## Contract
//!
//! - Register (or replace) the live guest for `extension_id`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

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
