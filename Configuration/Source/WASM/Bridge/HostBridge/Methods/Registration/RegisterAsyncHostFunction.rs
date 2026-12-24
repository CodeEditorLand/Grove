//! # WASM::Bridge::HostBridge::Methods::Registration::RegisterAsyncHostFunction: Register an async host function
//!
//! ## Contract
//!
//! - Register an async host function.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Bridge::HostBridge::Struct;

use crate::WASM::Bridge::HostBridge::Contract::Error::BridgeResult::Type as BridgeResult;
use crate::WASM::Bridge::HostBridge::Contract::Signature::FunctionSignature::Struct as FunctionSignature;
use crate::WASM::Bridge::HostBridge::Contract::Callback::AsyncHostFunctionCallback::Type as AsyncHostFunctionCallback;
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
	/// Register an async host function
	pub async fn RegisterAsyncHostFunction(
		&self,

		name:&str,

		signature:FunctionSignature,

		callback:AsyncHostFunctionCallback,
	) -> BridgeResult<()> {
		dev_log!("wasm", "Registering async host function: {}", name);

		let _ = self.host_functions.insert(
			name.to_string(),
			HostFunction {
				async_callback:Some(callback),
				callback:None,
				name:name.to_string(),
				signature,
			},
		);

		dev_log!(
			"wasm",
			"Async host function registered successfully: {}",
			name
		);

		Ok(())
	}
}
