//! # WASM::Bridge::FunctionExport::Methods::Conversion::ConvertReturnForGuest: Convert a callback's JSON reply to the guest result value
//!
//! ## Contract
//!
//! - Convert a callback's JSON reply to the guest result value.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Convert a callback's JSON reply to the guest result value.
	pub(in crate::WASM::Bridge::FunctionExport) fn ConvertReturnForGuest<T:'static>(
		return_type:&ReturnType,

		value:&serde_json::Value,

		caller:&mut Caller<'_, T>,

		allocator_export:Option<&str>,
	) -> Result<Val> {
		match return_type {
			ReturnType::Void => Ok(Val::I32(0)),

			ReturnType::I32 => Ok(Val::I32(JsonToI32(value)?)),

			ReturnType::I64 => Ok(Val::I64(JsonToI64(value)?)),

			ReturnType::F32 => {
				Ok(Val::F32((JsonToF64(value)? as f32).to_bits()))
			},

			ReturnType::F64 => Ok(Val::F64(JsonToF64(value)?.to_bits())),

			ReturnType::String => {
				let Text = value.as_str().ok_or_else(|| {
					anyhow::anyhow!(
						"string return expects a JSON string, got {}",
						value
					)
				})?;

				let Allocator = allocator_export.ok_or_else(|| {
					anyhow::anyhow!(
						"string return requires ExportConfig::guest_allocator"
					)
				})?;

				let Pointer = caller.AllocateLengthPrefixedString(
					Allocator,
					DefaultMemoryExport,
					Text,
				)?;

				Ok(Val::I32(Pointer as i32))
			},
		}
	}
}

use crate::WASM::Bridge::FunctionExport::Struct;

use crate::WASM::Bridge::FunctionExport::Contract::ExportConfig::Struct as ExportConfig;
use crate::WASM::Bridge::FunctionExport::Support::JsonToI32::Fn as JsonToI32;
use crate::WASM::Bridge::FunctionExport::Support::JsonToI64::Fn as JsonToI64;
use crate::WASM::Bridge::FunctionExport::Support::JsonToF64::Fn as JsonToF64;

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
