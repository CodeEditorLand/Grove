//! # WASM::Bridge::HostBridge::Methods::Invocation::ReceiveToWASM: Receive the next message addressed to WASM
//!
//! ## Contract
//!
//! - Receive the next message addressed to WASM.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeHostBridge {

	/// Receive the next message addressed to WASM
	pub async fn ReceiveToWASM(&self) -> Option<WASMMessage> {
		self.host_to_wasm_rx.lock().await.recv().await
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
			Contract::Message::WASMMessage::MessageWASMMessage as WASMMessage,
			BridgeHostBridge,
		},
	},
	dev_log,
};
