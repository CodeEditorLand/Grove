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
pub struct Struct {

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
		Bridge::FunctionExport::Struct as FunctionExportImpl,
		Engine::Runtime::{
			Contract::{
				StoreData::Struct as StoreData,
				WASMConfig::Struct as WASMConfig,
			},
			Struct as WASMRuntime,
		},
	},
	dev_log,
};
