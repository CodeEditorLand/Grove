//! # WASM::Bridge::EventDispatcher::Methods::Construction::New: Create a dispatcher with the default export names
//!
//! ## Contract
//!
//! - Create a dispatcher with the default export names.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeEventDispatcher {
	/// Create a dispatcher with the default export names.
	pub fn new() -> Self {
		Self {
			allocator_export: DefaultAllocatorExport.to_string(),

			event_export: DefaultEventExport.to_string(),

			free_export: DefaultFreeExport.to_string(),

			guests: Arc::new(Mutex::new(BBTreeMap::new())),

			memory_export: DefaultMemoryExport.to_string(),

			request_export: DefaultRequestExport.to_string(),
		}
	}
}

use std::sync::{Arc, Mutex};

use anyhow::Result;
use bbtree::BBTreeMap;
use serde::{Deserialize, Serialize};
use wasmtime::{Instance, Val};

use crate::{
	WASM::{
		Bridge::{
			EventDispatcher::{
				BridgeEventDispatcher,
				Constants::{
					DefaultEventExport::Const as DefaultEventExport,
					DefaultRequestExport::Const as DefaultRequestExport,
				},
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
