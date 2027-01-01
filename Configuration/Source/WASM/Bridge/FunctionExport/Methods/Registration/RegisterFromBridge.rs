//! # WASM::Bridge::FunctionExport::Methods::Registration::RegisterFromBridge: Copy the bridge's synchronous host functions into this export registry
//!
//! ## Contract
//!
//! - Copy the bridge's synchronous host functions into this export registry.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeFunctionExport {

	/// Copy the bridge's synchronous host functions into this export registry.
	///
	/// # Errors
	///
	/// Returns an error when `max_functions` is reached while copying.
	pub async fn RegisterFromBridge(
		&self,

		bridge:&HostBridgeImpl,
	) -> Result<usize> {
		let mut Count = 0usize;

		for (Name, Signature, Callback) in bridge.SnapshotSyncFunctions() {
			self.RegisterFunction(&Name, Signature, Callback).await?;

			Count += 1;
		}

		Ok(Count)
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
