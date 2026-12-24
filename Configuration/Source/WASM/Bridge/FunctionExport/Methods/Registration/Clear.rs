//! # WASM::Bridge::FunctionExport::Methods::Registration::Clear: Clear all registered functions
//!
//! ## Contract
//!
//! - Clear all registered functions.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Clear all registered functions
	pub async fn clear(&self) {
		dev_log!("wasm", "Clearing all registered host functions");

		let mut Names:Vec<String> = Vec::new();

		let _ = self.registry.functions.scan::<String, ()>(.., |Name, _| {
			Names.push(Name.clone());

			std::ops::ControlFlow::Continue(())
		});

		for Name in Names {
			self.registry.functions.remove(&Name);
		}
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
