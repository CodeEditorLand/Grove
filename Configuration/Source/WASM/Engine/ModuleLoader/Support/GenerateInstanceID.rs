//! # WASM::Engine::ModuleLoader::Support::GenerateInstanceID: Build a unique instance id from a UUID
//!
//! ## Contract
//!
//! - Build a unique instance id from a UUID.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Build a unique instance id from a UUID.
pub(in crate::WASM::Engine::ModuleLoader) fn Fn() -> String {

	format!("instance-{}", Hosted::Identity::UUID::Mint())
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
