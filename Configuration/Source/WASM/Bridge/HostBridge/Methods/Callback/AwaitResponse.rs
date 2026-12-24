//! # WASM::Bridge::HostBridge::Methods::Callback::AwaitResponse: Await the response delivered through the callback with `token`
//!
//! ## Contract
//!
//! - Await the response delivered through the callback with `token`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Bridge::HostBridge::Struct;

use crate::WASM::Bridge::HostBridge::Contract::Error::BridgeError::Enum as BridgeError;
use crate::WASM::Bridge::HostBridge::Contract::Error::BridgeResult::Type as BridgeResult;
use crate::WASM::Bridge::HostBridge::Contract::Message::HostResponse::Struct as HostResponse;

use std::sync::Arc;

use bbtree::BBTreeMap;
use anyhow::Result;
use bytes::Bytes;
use serde::{Serialize, de::DeserializeOwned};
use tokio::sync::{mpsc, oneshot};
use wasmtime::{Caller, Extern, Func, Linker, Store};

use crate::{
	WASM::Bridge::GuestMemory::{Constants::{DefaultAllocatorExport::Const as DefaultAllocatorExport, DefaultMemoryExport::Const as DefaultMemoryExport}, Contract::GuestMemoryContext::Trait as GuestMemoryContext},
	dev_log,
};

impl Struct {
	/// Await the response delivered through the callback with `token`
	///
	/// # Errors
	///
	/// Returns `BridgeClosed` when the token is unknown or the sender was
	/// dropped before a response arrived.
	pub async fn AwaitResponse(&self, token:u64) -> BridgeResult<HostResponse> {
		let Receiver = {
			let mut Receivers = self.async_receivers.lock().await;

			Receivers.remove(&token)
		};

		match Receiver {
			Some(rx) => rx.await.map_err(|_| BridgeError::BridgeClosed),

			None => Err(BridgeError::BridgeClosed),
		}
	}
}
