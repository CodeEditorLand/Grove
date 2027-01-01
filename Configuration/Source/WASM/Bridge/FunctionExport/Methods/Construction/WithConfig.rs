//! # WASM::Bridge::FunctionExport::Methods::Construction::WithConfig: Create with custom configuration
//!
//! ## Contract
//!
//! - Create with custom configuration.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeFunctionExport {
	/// Create with custom configuration
	pub fn WithConfig(bridge: Arc<HostBridge>, config: ExportConfig) -> Self {
		Self {
			config,

			registry: Arc::new(HostFunctionRegistry {
				bridge,
				functions: Arc::new(BBTreeMap::new()),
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
			BridgeFunctionExport,
			Contract::{
				ExportConfig::ExportConfiguration as ExportConfig,
				HostFunctionRegistry::ContractHostFunctionRegistry as HostFunctionRegistry,
			},
		},
		GuestMemory::{
			Constants::DefaultMemoryExport::Const as DefaultMemoryExport,
			Contract::GuestMemoryContext::ContractGuestMemoryContext as GuestMemoryContext,
		},
		HostBridge::{
			BridgeHostBridge as HostBridgeImpl,
			BridgeHostBridge as HostBridge,
			Contract::{
				Callback::HostFunctionCallback::CallbackHostFunctionCallback as HostFunctionCallback,
				Signature::{
					FunctionSignature::SignatureFunctionSignature as FunctionSignature,
					ParamType::SignatureParamType as ParamType,
					ReturnType::SignatureReturnType as ReturnType,
				},
			},
		},
	},
	dev_log,
};
