//! # WASM::Bridge::HostBridge::Methods::Callback::GetCallback: Get callback by token
//!
//! ## Contract
//!
//! - Get callback by token.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeHostBridge {

	/// Get callback by token
	pub async fn GetCallback(&self, token:u64) -> Option<AsyncCallback> {
		self.async_callbacks.remove(&token)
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
		HostBridge::{
			Contract::Callback::AsyncCallback::CallbackAsyncCallback as AsyncCallback,
			BridgeHostBridge,
		},
	},
	dev_log,
};
