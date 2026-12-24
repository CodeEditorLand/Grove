//! # WASM::Bridge::HostBridge::Methods::Invocation::SendToWASM: Send a message to WASM
//!
//! ## Contract
//!
//! - Send a message to WASM.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Send a message to WASM
	pub async fn SendToWASM(&self, message:WASMMessage) -> BridgeResult<()> {
		let function_name = message.function.clone();

		self.host_to_wasm_tx
			.send(message)
			.map_err(|_| BridgeError::BridgeClosed)?;

		dev_log!("wasm", "Message sent to WASM: {}", function_name);

		Ok(())
	}
}

use crate::WASM::Bridge::HostBridge::Struct;

use crate::WASM::Bridge::HostBridge::Contract::Error::BridgeError::Enum as BridgeError;
use crate::WASM::Bridge::HostBridge::Contract::Error::BridgeResult::Type as BridgeResult;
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
