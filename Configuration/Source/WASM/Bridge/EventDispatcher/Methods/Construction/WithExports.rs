//! # WASM::Bridge::EventDispatcher::Methods::Construction::WithExports: Create a dispatcher with custom event/request export names
//!
//! ## Contract
//!
//! - Create a dispatcher with custom event/request export names.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeEventDispatcher {

	/// Create a dispatcher with custom event/request export names.
	pub fn WithExports(event_export:&str, request_export:&str) -> Self {
		let mut dispatcher = Self::new();

		dispatcher.event_export = event_export.to_string();

		dispatcher.request_export = request_export.to_string();

		dispatcher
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
