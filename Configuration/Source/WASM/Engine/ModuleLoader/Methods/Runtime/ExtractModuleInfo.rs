//! # WASM::Engine::ModuleLoader::Methods::Runtime::ExtractModuleInfo: Extract module information from a compiled module
//!
//! ## Contract
//!
//! - Extract module information from a compiled module.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineModuleLoader {
	/// Extract module information from a compiled module
	pub(in crate::WASM::Engine::ModuleLoader) fn ExtractModuleInfo(
		&self,

		module: &Module,
	) -> ModuleInfo {
		let mut exports = Exports {
			functions: Vec::new(),

			Globals: Vec::new(),

			memories: Vec::new(),

			tables: Vec::new(),
		};

		let mut imports = Vec::new();

		for export in module.exports() {
			match export.ty() {
				wasmtime::ExternType::Func(_) => {
					exports.functions.push(export.name().to_string())
				},

				wasmtime::ExternType::Memory(_) => {
					exports.memories.push(export.name().to_string())
				},

				wasmtime::ExternType::Table(_) => {
					exports.tables.push(export.name().to_string())
				},

				wasmtime::ExternType::Global(_) => {
					exports.Globals.push(export.name().to_string())
				},

				_ => {},
			}
		}

		for import in module.imports() {
			imports.push(ImportDeclaration {
				kind: match import.ty() {
					wasmtime::ExternType::Func(_) => ImportKind::Function,

					wasmtime::ExternType::Memory(_) => ImportKind::Memory,

					wasmtime::ExternType::Table(_) => ImportKind::Table,

					wasmtime::ExternType::Global(_) => ImportKind::Global,

					_ => ImportKind::Tag,
				},
				module: import.module().to_string(),
				name: import.name().to_string(),
			});
		}

		ModuleInfo {
			exports, // Would need to parse name section

			imports,

			name: module.name().map(str::to_string),
		}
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
		Engine::{
			ModuleLoader::{
				Contract::{
					Declaration::{
						ImportDeclaration::DeclarationImportDeclaration as ImportDeclaration,
						ImportKind::DeclarationImportKind as ImportKind,
					},
					Instance::{
						Exports::InstanceExports as Exports,
						ModuleInfo::InstanceModuleInfo as ModuleInfo,
					},
				},
				EngineModuleLoader,
			},
			Runtime::{
				Contract::{
					StoreData::ContractStoreData as StoreData,
					WASMConfig::WASMConfiguration as WASMConfig,
				},
				EngineRuntime as WASMRuntime,
			},
		},
	},
	dev_log,
};
