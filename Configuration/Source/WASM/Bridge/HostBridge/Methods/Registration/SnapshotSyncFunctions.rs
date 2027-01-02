//! # WASM::Bridge::HostBridge::Methods::Registration::SnapshotSyncFunctions: snapshot the synchronous host functions as `(name, signature, callback)` triples for the linker
//!
//! ## Contract
//!
//! - snapshot the synchronous host functions as `(name, signature, callback)`
//!   triples for the linker.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeHostBridge {
	/// Snapshot the synchronous host functions as `(name, signature, callback)`
	/// triples so another registry (such as `FunctionExportImpl`) can export
	/// them to a Wasmtime linker.
	pub fn SnapshotSyncFunctions(
		&self,
	) -> Vec<(String, FunctionSignature, HostFunctionCallback)> {
		let mut Out = Vec::new();

		let _ = self.host_functions.scan::<String, ()>(.., |Name, Func| {
			if let Some(Callback) = Func.callback {
				Out.push((Name.clone(), Func.signature.clone(), Callback));
			}

			std::ops::ControlFlow::Continue(())
		});

		Out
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
			BridgeHostBridge,
			Contract::{
				Callback::HostFunctionCallback::CallbackHostFunctionCallback as HostFunctionCallback,
				Signature::FunctionSignature::SignatureFunctionSignature as FunctionSignature,
			},
		},
	},
	dev_log,
};
