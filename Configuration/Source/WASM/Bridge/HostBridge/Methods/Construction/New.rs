//! # WASM::Bridge::HostBridge::Methods::Construction::New: Create a new host bridge
//!
//! ## Contract
//!
//! - Create a new host bridge.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeHostBridge {
	/// Create a new host bridge
	pub fn new() -> Self {
		let (wasm_to_host_tx, wasm_to_host_rx) = mpsc::unbounded_channel();

		let (host_to_wasm_tx, host_to_wasm_rx) = mpsc::unbounded_channel();

		// Both ends of each channel stay alive for the bridge's lifetime: the
		// host-to-WASM receiver is retained here (and drained by
		// `ReceiveToWASM`), and the WASM-to-host sender is retained so
		// `SendFromWASM` can push messages the host reads through
		// `ReceiveFromWASM`.
		Self {
			async_callbacks: Arc::new(BBTreeMap::new()),

			async_receivers: Arc::new(
				tokio::sync::Mutex::new(BBTreeMap::new()),
			),

			host_functions: Arc::new(BBTreeMap::new()),

			host_to_wasm_rx: Arc::new(tokio::sync::Mutex::new(host_to_wasm_rx)),

			host_to_wasm_tx,

			next_callback_token: Arc::new(std::sync::atomic::AtomicU64::new(0)),

			wasm_to_host_rx: Arc::new(tokio::sync::Mutex::new(wasm_to_host_rx)),

			wasm_to_host_tx,
		}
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
			Contract::GuestMemoryContext::ContractGuestMemoryContext as GuestMemoryContext,
		},
		HostBridge::BridgeHostBridge,
	},
	dev_log,
};
