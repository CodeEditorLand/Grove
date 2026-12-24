//! # WASM::Bridge::FunctionExport::Methods::Construction::WithConfig: Create with custom configuration
//!
//! ## Contract
//!
//! - Create with custom configuration.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Bridge::FunctionExport::Struct;

use crate::WASM::Bridge::FunctionExport::Contract::HostFunctionRegistry::Struct as HostFunctionRegistry;
use crate::WASM::Bridge::FunctionExport::Contract::ExportConfig::Struct as ExportConfig;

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

impl Struct {
	/// Create with custom configuration
	pub fn WithConfig(bridge:Arc<HostBridge>, config:ExportConfig) -> Self {
		Self {
			config,

			registry:Arc::new(HostFunctionRegistry {
				bridge,
				functions:Arc::new(BBTreeMap::new()),
			}),
		}
	}
}
