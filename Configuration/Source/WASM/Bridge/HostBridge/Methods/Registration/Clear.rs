//! # WASM::Bridge::HostBridge::Methods::Registration::Clear: Clear all registered functions
//!
//! ## Contract
//!
//! - Clear all registered functions.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeHostBridge {

	/// Clear all registered functions
	pub async fn clear(&self) {
		dev_log!("wasm", "Clearing all registered host functions");

		let mut Names:Vec<String> = Vec::new();

		let _ = self.host_functions.scan::<String, ()>(.., |Name, _| {
			Names.push(Name.clone());

			std::ops::ControlFlow::Continue(())
		});

		for Name in Names {
			self.host_functions.remove(&Name);
		}

		let mut Tokens:Vec<u64> = Vec::new();

		let _ = self.async_callbacks.scan::<u64, ()>(.., |Token, _| {
			Tokens.push(*Token);

			std::ops::ControlFlow::Continue(())
		});

		for Token in Tokens {
			self.async_callbacks.remove(&Token);
		}

		self.async_receivers.lock().await.clear();
	}
}

use std::sync::Arc;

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
			Contract::GuestMemoryContext::ContractGuestMemoryContext as GuestMemoryContext,
		},
		HostBridge::BridgeHostBridge,
	},
	dev_log,
};
