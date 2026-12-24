//! # WASM::Bridge::FunctionExport::Methods::Registration::RegisterFunctions: Register multiple host functions
//!
//! ## Contract
//!
//! - Register multiple host functions.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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

use crate::WASM::Bridge::FunctionExport::Struct;

use std::sync::Arc;

use bbtree::BBTreeMap;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use wasmtime::{Caller, Linker, Val};

use crate::{
	WASM::Bridge::{
		GuestMemory::{
			Constants::DefaultMemoryExport::Const as DefaultMemoryExport,
			Contract::GuestMemoryContext::Trait as GuestMemoryContext,
		},
		HostBridge::{
			Contract::{
				Callback::HostFunctionCallback::Type as HostFunctionCallback,
				Signature::{
					FunctionSignature::Struct as FunctionSignature,
					ParamType::Enum as ParamType,
					ReturnType::Enum as ReturnType,
				},
			},
			Struct as HostBridgeImpl,
			Struct as HostBridge,
		},
	},
	dev_log,
};
