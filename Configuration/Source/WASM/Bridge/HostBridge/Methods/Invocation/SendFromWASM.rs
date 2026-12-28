//! # WASM::Bridge::HostBridge::Methods::Invocation::SendFromWASM: Push a message from WASM into the host receiver queue
//!
//! ## Contract
//!
//! - Push a message from WASM into the host receiver queue.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Push a message from WASM into the host receiver queue
	pub fn SendFromWASM(&self, message:WASMMessage) -> BridgeResult<()> {
		self.wasm_to_host_tx
			.send(message)
			.map_err(|_| BridgeError::BridgeClosed)?;

		Ok(())
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;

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
			Contract::GuestMemoryContext::Trait as GuestMemoryContext,
		},
		HostBridge::{
			Contract::{
				Error::{
					BridgeError::Enum as BridgeError,
					BridgeResult::Type as BridgeResult,
				},
				Message::WASMMessage::Struct as WASMMessage,
			},
			Struct,
		},
	},
	dev_log,
};
