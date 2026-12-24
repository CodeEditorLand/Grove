//! # WASM::Bridge::EventDispatcher::Methods::Provider::CallProvider: Invoke a provider callback registered by an extension
//!
//! ## Contract
//!
//! - Invoke a provider callback registered by an extension.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Invoke a provider callback registered by an extension.
	///
	/// The request envelope is `{ "kind": "provider", "provider", "id",
	/// "callback", "args" }` and is sent through [`Self::CallGuest`].
	///
	/// # Errors
	///
	/// Returns the errors of [`Self::CallGuest`].
	pub async fn CallProvider(
		&self,

		extension_id:&str,

		provider:&str,

		id:&str,

		callback:&str,

		args:serde_json::Value,
	) -> Result<Option<serde_json::Value>> {
		let request = serde_json::json!({
			"args": args,
			"callback": callback,
			"id": id,
			"kind": "provider",
			"provider": provider,
		});

		self.CallGuest(extension_id, &request).await
	}
}

use crate::WASM::Bridge::EventDispatcher::Struct;

use std::{
	sync::{Arc, Mutex},
	time::Instant,
};

use anyhow::Result;
use bbtree::BBTreeMap;
use serde::{Deserialize, Serialize};
use wasmtime::{Instance, Val};

use crate::{
	WASM::{
		Bridge::GuestMemory::{
			Constants::{
				DefaultAllocatorExport::Const as DefaultAllocatorExport,
				DefaultFreeExport::Const as DefaultFreeExport,
				DefaultMemoryExport::Const as DefaultMemoryExport,
				MaxTransferBytes::Const as MaxTransferBytes,
			},
			Contract::GuestMemoryContext::Trait as GuestMemoryContext,
			Store::StoreInstance::Struct as StoreInstance,
		},
		Engine::ModuleLoader::Contract::Instance::WASMInstance::Struct as WASMInstance,
	},
	dev_log,
};
