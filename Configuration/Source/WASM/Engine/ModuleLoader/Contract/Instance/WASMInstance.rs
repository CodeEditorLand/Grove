//! # WASM::Engine::ModuleLoader::Contract::Instance::WASMInstance: Module instance with store
//!
//! ## Contract
//!
//! - Module instance with store.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Module instance with store
pub struct InstanceWASMInstance {

	/// The WASM instance
	pub instance:Instance,

	/// The associated store
	pub store:Store<StoreData>,

	/// Instance ID
	pub id:String,

	/// Module reference
	pub module:Arc<Module>,
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use anyhow::{Context, Result};

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use wasmtime::{Instance, Linker, Module, Store};

use crate::{
	WASM::{
		Bridge::FunctionExport::BridgeFunctionExport as FunctionExportImpl,
		Engine::Runtime::{
			Contract::{
				StoreData::ContractStoreData as StoreData,
				WASMConfig::WASMConfiguration as WASMConfig,
			},
			EngineRuntime as WASMRuntime,
		},
	},
	dev_log,
};
