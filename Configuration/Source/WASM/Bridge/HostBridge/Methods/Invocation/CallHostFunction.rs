//! # WASM::Bridge::HostBridge::Methods::Invocation::CallHostFunction: Call a host function from WASM
//!
//! ## Contract
//!
//! - Call a host function from WASM.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Bridge::HostBridge::Struct;

use crate::WASM::Bridge::HostBridge::Contract::Error::BridgeError::Enum as BridgeError;
use crate::WASM::Bridge::HostBridge::Contract::Error::BridgeResult::Type as BridgeResult;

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
	/// Call a host function from WASM
	pub async fn CallHostFunction(
		&self,

		function_name:&str,

		args:Vec<Bytes>,
	) -> BridgeResult<Bytes> {
		dev_log!("wasm", "Calling host function: {}", function_name);

		let Callbacks = self
			.host_functions
			.read(function_name, |_, func| (func.callback, func.async_callback))
			.ok_or_else(|| {
				BridgeError::FunctionNotFound(function_name.to_string())
			})?;

		match Callbacks.0 {
			Some(callback) => {
				// Synchronous call
				let result = callback(args).map_err(|e| {
					BridgeError::HostFunctionError(format!(
						"{}: {}",
						function_name, e
					))
				})?;

				dev_log!(
					"wasm",
					"Host function call completed: {}",
					function_name
				);

				Ok(result)
			},

			_ => {
				match Callbacks.1 {
					Some(async_callback) => {
						// Async call
						let future = async_callback(args);

						dev_log!(
							"wasm",
							"Async host function call completed: {}",
							function_name
						);

						Ok(future.await.map_err(|e| {
							BridgeError::HostFunctionError(format!(
								"{}: {}",
								function_name, e
							))
						})?)
					},

					_ => {
						Err(BridgeError::FunctionNotFound(format!(
							"No callback for function: {}",
							function_name
						)))
					},
				}
			},
		}
	}
}
