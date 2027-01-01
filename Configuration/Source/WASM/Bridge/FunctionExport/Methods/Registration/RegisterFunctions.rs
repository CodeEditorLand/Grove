//! # WASM::Bridge::FunctionExport::Methods::Registration::RegisterFunctions: Register multiple host functions
//!
//! ## Contract
//!
//! - Register multiple host functions.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeFunctionExport {

	/// Register multiple host functions
	///
	/// # Errors
	///
	/// Returns an error when the two vectors have different lengths or a
	/// registration fails.
	pub async fn RegisterFunctions(
		&self,

		signatures:Vec<FunctionSignature>,

		callbacks:Vec<HostFunctionCallback>,
	) -> Result<()> {
		if signatures.len() != callbacks.len() {
			return Err(anyhow::anyhow!(
				"Number of signatures must match number of callbacks"
			));
		}

		for (sig, callback) in signatures.into_iter().zip(callbacks) {
			let name = sig.name.clone();

			self.RegisterFunction(&name, sig, callback).await?;
		}

		Ok(())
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
