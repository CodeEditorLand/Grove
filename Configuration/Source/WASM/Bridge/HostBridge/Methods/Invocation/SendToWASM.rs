//! # WASM::Bridge::HostBridge::Methods::Invocation::SendToWASM: Send a message to WASM
//!
//! ## Contract
//!
//! - Send a message to WASM.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeHostBridge {

	/// Send a message to WASM
	pub async fn SendToWASM(&self, message:WASMMessage) -> BridgeResult<()> {
		dev_log!("wasm", "Sending message to WASM: {}", message.function);

		self.host_to_wasm_tx
			.send(message)
			.map_err(|_| BridgeError::BridgeClosed)?;

		Ok(())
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
			Contract::{
				Error::{
					BridgeError::ErrorBridgeError as BridgeError,
					BridgeResult::ErrorBridgeResult as BridgeResult,
				},
				Message::WASMMessage::MessageWASMMessage as WASMMessage,
			},
			BridgeHostBridge,
		},
	},
	dev_log,
};
