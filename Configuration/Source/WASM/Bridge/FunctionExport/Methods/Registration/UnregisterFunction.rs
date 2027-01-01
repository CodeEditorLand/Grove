//! # WASM::Bridge::FunctionExport::Methods::Registration::UnregisterFunction: Unregister a function
//!
//! ## Contract
//!
//! - Unregister a function.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeFunctionExport {

	/// Unregister a function
	pub async fn UnregisterFunction(&self, name:&str) -> Result<bool> {
		let removed = self.registry.functions.remove(name).is_some();

		if removed {
			dev_log!("wasm", "Unregistered host function: {}", name);
		} else {
			dev_log!(
				"wasm",

				"warn: attempted to unregister non-existent function: {}",

				name
			);
		}

		Ok(removed)
	}
}

use std::sync::Arc;

use anyhow::Result;

use serde::{Deserialize, Serialize};

use wasmtime::{Caller, Linker, Val};

use crate::{
	WASM::Bridge::{
		FunctionExport::BridgeFunctionExport,
		GuestMemory::{
			Constants::DefaultMemoryExport::Const as DefaultMemoryExport,
			Contract::GuestMemoryContext::ContractGuestMemoryContext as GuestMemoryContext,
		},
		HostBridge::{
			Contract::{
				Callback::HostFunctionCallback::CallbackHostFunctionCallback as HostFunctionCallback,
				Signature::{
					FunctionSignature::SignatureFunctionSignature as FunctionSignature,
					ParamType::SignatureParamType as ParamType,
					ReturnType::SignatureReturnType as ReturnType,
				},
			},
			BridgeHostBridge as HostBridgeImpl,
			BridgeHostBridge as HostBridge,
		},
	},
	dev_log,
};
