//! # WASM::Bridge::EventDispatcher::Methods::Registry::Guest: Look up the live guest handle for `extension_id`
//!
//! ## Contract
//!
//! - Look up the live guest handle for `extension_id`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Look up the live guest handle for `extension_id`.
	pub(in crate::WASM::Bridge::EventDispatcher) fn Guest(
		&self,

		extension_id:&str,
	) -> Option<Arc<Mutex<WASMInstance>>> {
		self.guests
			.lock()
			.ok()
			.and_then(|Guests| Guests.get_cloned(extension_id))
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
