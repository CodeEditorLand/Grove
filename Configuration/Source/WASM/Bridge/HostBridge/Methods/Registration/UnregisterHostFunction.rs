//! # WASM::Bridge::HostBridge::Methods::Registration::UnregisterHostFunction: Unregister a host function
//!
//! ## Contract
//!
//! - Unregister a host function.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Unregister a host function
	pub async fn UnregisterHostFunction(&self, name:&str) -> bool {
		let removed = self.host_functions.remove(name).is_some();

		if removed {
			dev_log!("wasm", "Host function unregistered: {}", name);
		}

		removed
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use anyhow::Result;

use bytes::Bytes;

use serde::{Serialize, de::DeserializeOwned};

use tokio::sync::{mpsc, oneshot};

use wasmtime::{Caller, Extern, Func, Linker, Store};

use crate::{
	WASM::Bridge::{
		GuestMemory::{
			Constants::{
				DefaultAllocatorExport::Const as DefaultAllocatorExport,
				DefaultMemoryExport::Const as DefaultMemoryExport,
			},
			Contract::GuestMemoryContext::Trait as GuestMemoryContext,
		},
		HostBridge::Struct,
	},
	dev_log,
};
