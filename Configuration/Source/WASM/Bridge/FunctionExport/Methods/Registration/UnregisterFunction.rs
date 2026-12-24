//! # WASM::Bridge::FunctionExport::Methods::Registration::UnregisterFunction: Unregister a function
//!
//! ## Contract
//!
//! - Unregister a function.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

impl Struct {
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
