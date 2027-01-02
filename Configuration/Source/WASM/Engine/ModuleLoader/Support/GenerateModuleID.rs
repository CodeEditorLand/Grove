//! # WASM::Engine::ModuleLoader::Support::GenerateModuleID: build a module id from the module name, or from a UUID when the name is absent
//!
//! ## Contract
//!
//! - build a module id from the module name, or from a UUID when the name is
//!   absent.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Build a module id from the module name, or from a UUID when the name is
/// absent.
pub(in crate::WASM::Engine::ModuleLoader) fn Fn(
	name: &Option<String>,
) -> String {
	match name {
		Some(n) => format!("module-{}", n.to_lowercase().replace(' ', "-")),

		None => format!("module-{}", Hosted::Identity::UUID::Mint()),
	}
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
