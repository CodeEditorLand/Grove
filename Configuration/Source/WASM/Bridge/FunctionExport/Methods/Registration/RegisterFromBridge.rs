//! # WASM::Bridge::FunctionExport::Methods::Registration::RegisterFromBridge: Copy the bridge's synchronous host functions into this export registry
//!
//! ## Contract
//!
//! - Copy the bridge's synchronous host functions into this export registry.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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
