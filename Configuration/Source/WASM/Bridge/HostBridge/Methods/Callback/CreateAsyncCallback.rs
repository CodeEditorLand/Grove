//! # WASM::Bridge::HostBridge::Methods::Callback::CreateAsyncCallback: Create async callback
//!
//! ## Contract
//!
//! - Create async callback.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeHostBridge {

	/// Create async callback
	pub async fn CreateAsyncCallback(
		&self,

		message_id:String,
	) -> (AsyncCallback, u64) {
		let token = self
			.next_callback_token
			.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

		let (tx, rx) = oneshot::channel();

		// Create callback with Arc-wrapped sender
		let callback = AsyncCallback {
			message_id:message_id.clone(),

			sender:Arc::new(tokio::sync::Mutex::new(Some(tx))),
		};

		let _ = self.async_callbacks.insert(token, callback.clone());

		let _ = self.async_receivers.lock().await.insert(token, rx);

		(callback, token)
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
