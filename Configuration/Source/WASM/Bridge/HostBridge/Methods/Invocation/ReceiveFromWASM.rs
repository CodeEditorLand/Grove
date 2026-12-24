//! # WASM::Bridge::HostBridge::Methods::Invocation::ReceiveFromWASM: Receive a message from WASM (blocking)
//!
//! ## Contract
//!
//! - Receive a message from WASM (blocking).
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Bridge::HostBridge::Struct;

use crate::WASM::Bridge::HostBridge::Contract::Message::WASMMessage::Struct as WASMMessage;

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
	/// Receive a message from WASM (blocking)
	pub async fn ReceiveFromWASM(&mut self) -> Option<WASMMessage> {
		self.wasm_to_host_rx.lock().await.recv().await
	}
}
