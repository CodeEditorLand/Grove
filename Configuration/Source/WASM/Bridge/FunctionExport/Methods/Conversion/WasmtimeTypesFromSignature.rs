//! # WASM::Bridge::FunctionExport::Methods::Conversion::WasmtimeTypesFromSignature: Convert our signature to the wasmtime `ValType` lists
//!
//! ## Contract
//!
//! - Convert our signature to the wasmtime `ValType` lists.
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
	/// Convert our signature to the wasmtime `ValType` lists.
	pub(in crate::WASM::Bridge::FunctionExport) fn WasmtimeTypesFromSignature(
		sig:&FunctionSignature,
	) -> (Vec<wasmtime::ValType>, Vec<wasmtime::ValType>) {
		let Params = sig
			.param_types
			.iter()
			.map(|Each| {
				match Each {
					ParamType::I32 | ParamType::Ptr | ParamType::Length => {
						wasmtime::ValType::I32
					},

					ParamType::I64 => wasmtime::ValType::I64,

					ParamType::F32 => wasmtime::ValType::F32,

					ParamType::F64 => wasmtime::ValType::F64,
				}
			})
			.collect();

		let Results = match &sig.return_type {
			Some(ReturnType::I32) => vec![wasmtime::ValType::I32],

			Some(ReturnType::I64) => vec![wasmtime::ValType::I64],

			Some(ReturnType::F32) => vec![wasmtime::ValType::F32],

			Some(ReturnType::F64) => vec![wasmtime::ValType::F64],

			Some(ReturnType::String) => vec![wasmtime::ValType::I32],

			Some(ReturnType::Void) | None => Vec::new(),
		};

		(Params, Results)
	}
}
