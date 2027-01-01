//! # WASM::Engine::ModuleLoader::Support::ComputeHashValue: Content hash of WASM bytes used as the loader-cache key
//!
//! ## Contract
//!
//! - `Fn(wasm_bytes) -> String`: the lowercase 16-character FNV-1a 64-bit hex
//!   digest (`Hosted::Digest::Fnv64`) of the WASM bytes, used as the
//!   loader-cache key.
//!
//! ## Limits
//!
//! - Non-cryptographic content key; it is not a signature or integrity proof.

/// Content hash of WASM bytes used as the loader-cache key.
pub(in crate::WASM::Engine::ModuleLoader) fn Fn(wasm_bytes:&[u8]) -> String {

	Hosted::Digest::Fnv64::Fn(wasm_bytes)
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
