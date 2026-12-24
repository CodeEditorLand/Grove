//! # WASM::Bridge::EventDispatcher::Methods::Registry::RegisteredExtensions: List extension ids with a live guest
//!
//! ## Contract
//!
//! - List extension ids with a live guest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Bridge::EventDispatcher::Struct;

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
		Bridge::GuestMemory::{
			Constants::{
				DefaultAllocatorExport::Const as DefaultAllocatorExport,
				DefaultFreeExport::Const as DefaultFreeExport,
				DefaultMemoryExport::Const as DefaultMemoryExport,
				MaxTransferBytes::Const as MaxTransferBytes,
			},
			Contract::GuestMemoryContext::Trait as GuestMemoryContext,
			Store::StoreInstance::Struct as StoreInstance,
		},
		Engine::ModuleLoader::Contract::Instance::WASMInstance::Struct as WASMInstance,
	},
	dev_log,
};

impl Struct {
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
}
