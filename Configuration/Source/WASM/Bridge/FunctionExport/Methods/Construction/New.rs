//! # WASM::Bridge::FunctionExport::Methods::Construction::New: Create a new function export manager
//!
//! ## Contract
//!
//! - Create a new function export manager.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeFunctionExport {

	/// Create a new function export manager
	pub fn new(bridge:Arc<HostBridge>) -> Self {
		Self {
			config:ExportConfig::default(),

			registry:Arc::new(HostFunctionRegistry {
				bridge,
				functions:Arc::new(BBTreeMap::new()),
			}),
		}
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use anyhow::Result;

use serde::{Deserialize, Serialize};

use wasmtime::{Caller, Linker, Val};

use crate::{
	WASM::Bridge::{
		FunctionExport::{
			Contract::{
				ExportConfig::ExportConfiguration as ExportConfig,
				HostFunctionRegistry::ContractHostFunctionRegistry as HostFunctionRegistry,
			},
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
