//! # WASM::Bridge::FunctionExport::Methods::Construction::New: Create a new function export manager
//!
//! ## Contract
//!
//! - Create a new function export manager.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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
