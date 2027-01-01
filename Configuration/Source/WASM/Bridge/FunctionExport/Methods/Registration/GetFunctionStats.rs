//! # WASM::Bridge::FunctionExport::Methods::Registration::GetFunctionStats: Get function statistics
//!
//! ## Contract
//!
//! - Get function statistics.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeFunctionExport {

	/// Get function statistics
	pub async fn GetFunctionStats(&self, name:&str) -> Option<FunctionStatsRow> {
		self.registry.functions.read(name, |_, f| f.stats.clone())
	}
}

use std::sync::Arc;

use anyhow::Result;

use serde::{Deserialize, Serialize};

use wasmtime::{Caller, Linker, Val};

use crate::{
	WASM::Bridge::{
		FunctionExport::{
			Contract::FunctionStats::{ContractFunctionStats as FunctionStats, FunctionStatsRow},
			BridgeFunctionExport,
		},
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
