//! # WASM::Bridge::HostBridge::Methods::Registration::RegisterAsyncHostFunction: Register an async host function
//!
//! ## Contract
//!
//! - Register an async host function.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeHostBridge {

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
				Callback::AsyncHostFunctionCallback::CallbackAsyncHostFunctionCallback as AsyncHostFunctionCallback,
				Error::BridgeResult::ErrorBridgeResult as BridgeResult,
				Function::ContractFunction as HostFunction,
				Signature::FunctionSignature::SignatureFunctionSignature as FunctionSignature,
			},
			BridgeHostBridge,
		},
	},
	dev_log,
};
