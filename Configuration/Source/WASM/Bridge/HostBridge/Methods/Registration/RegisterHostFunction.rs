//! # WASM::Bridge::HostBridge::Methods::Registration::RegisterHostFunction: Register a host function to be exported to WASM
//!
//! ## Contract
//!
//! - Register a host function to be exported to WASM.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Bridge::HostBridge::Struct;

use crate::WASM::Bridge::HostBridge::Contract::Error::BridgeResult::Type as BridgeResult;
use crate::WASM::Bridge::HostBridge::Contract::Signature::FunctionSignature::Struct as FunctionSignature;
use crate::WASM::Bridge::HostBridge::Contract::Callback::HostFunctionCallback::Type as HostFunctionCallback;
use crate::WASM::Bridge::HostBridge::Contract::Function::Struct as HostFunction;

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
	/// Register a host function to be exported to WASM
	pub async fn RegisterHostFunction(
		&self,

		name:&str,

		signature:FunctionSignature,

		callback:HostFunctionCallback,
	) -> BridgeResult<()> {
		dev_log!("wasm", "Registering host function: {}", name);

		if self.host_functions.contains_key(name) {
			dev_log!(
				"wasm",
				"warn: host function already registered: {}",
				name
			);
		}

		let _ = self.host_functions.insert(
			name.to_string(),
			HostFunction {
				async_callback:None,
				callback:Some(callback),
				name:name.to_string(),
				signature,
			},
		);

		dev_log!("wasm", "Host function registered successfully: {}", name);

		Ok(())
	}
}
