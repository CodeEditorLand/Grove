//! # WASM::Bridge::HostBridge::Methods::Callback::GetCallback: Get callback by token
//!
//! ## Contract
//!
//! - Get callback by token.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Bridge::HostBridge::Struct;

use crate::WASM::Bridge::HostBridge::Contract::Callback::AsyncCallback::Struct as AsyncCallback;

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
	/// Get callback by token
	pub async fn GetCallback(&self, token:u64) -> Option<AsyncCallback> {
		self.async_callbacks.remove(&token)
	}
}
