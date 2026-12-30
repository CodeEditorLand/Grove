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
	pub(in crate::WASM::Bridge::FunctionExport) fn ConvertReturnForGuest<
		T:'static,

	>(
		return_type:&ReturnType,

		value:&serde_json::Value,

		caller:&mut Caller<'_, T>,

		allocator_export:Option<&str>,
	) -> Result<Val> {
		match return_type {
			ReturnType::Void => Ok(Val::I32(0)),

			ReturnType::I32 => Ok(Val::I32(JSONToI32(value)?)),

			ReturnType::I64 => Ok(Val::I64(JSONToI64(value)?)),

			ReturnType::F32 => {
				Ok(Val::F32((JSONToF64(value)? as f32).to_bits()))
			},

			ReturnType::F64 => Ok(Val::F64(JSONToF64(value)?.to_bits())),

			ReturnType::String => {
				let Text = value.as_str().ok_or_else(|| {
					anyhow::anyhow!(
						"string return expects a JSON string, got {}",

						value
					)
				})?;

				Ok(Val::I32(caller.AllocateLengthPrefixedString(
					allocator_export.ok_or_else(|| {
						anyhow::anyhow!(
							"string return requires ExportConfig::guest_allocator"
						)
					})?,

					DefaultMemoryExport,

					Text,
				)? as i32))
			},
		}
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use anyhow::Result;

use serde::{Deserialize, Serialize};

use wasmtime::{Caller, Linker, Val};

use crate::{
	WASM::Bridge::{
		FunctionExport::{
			Contract::ExportConfig::Struct as ExportConfig,
			Struct,
			Support::{
				JSONToF64::Fn as JSONToF64,
				JSONToI32::Fn as JSONToI32,
				JSONToI64::Fn as JSONToI64,
			},
		},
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
