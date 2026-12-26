//! # WASM::Bridge::HostBridge::Methods::Registration::GetHostFunctions: Get all registered host functions
//!
//! ## Contract
//!
//! - Get all registered host functions.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Get all registered host functions
	pub async fn GetHostFunctions(&self) -> Vec<String> {
		let mut Names = Vec::new();

		let _ = self.host_functions.scan::<String, ()>(.., |Name, _| {
			Names.push(Name.clone());

			std::ops::ControlFlow::Continue(())
		});

		Names
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use anyhow::Result;

use bytes::Bytes;

use serde::{Serialize, de::DeserializeOwned};

use tokio::sync::{mpsc, oneshot};

use wasmtime::{Caller, Extern, Func, Linker, Store};

use crate::{
	WASM::Bridge::{
		GuestMemory::{
			Constants::{
				DefaultAllocatorExport::Const as DefaultAllocatorExport,
				DefaultMemoryExport::Const as DefaultMemoryExport,
			},
			Contract::GuestMemoryContext::Trait as GuestMemoryContext,
		},
		HostBridge::Struct,
	},
	dev_log,
};
