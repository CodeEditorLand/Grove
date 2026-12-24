//! # WASM::Bridge::HostBridge::Methods::Invocation::SendFromWASM: Push a message from WASM into the host receiver queue
//!
//! ## Contract
//!
//! - Push a message from WASM into the host receiver queue.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

impl Struct {
	/// Push a message from WASM into the host receiver queue
	pub fn SendFromWASM(&self, message:WASMMessage) -> BridgeResult<()> {
		self.wasm_to_host_tx
			.send(message)
			.map_err(|_| BridgeError::BridgeClosed)?;

		Ok(())
	}
}
