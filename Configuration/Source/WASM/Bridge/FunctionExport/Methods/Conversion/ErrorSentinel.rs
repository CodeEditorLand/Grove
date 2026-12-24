//! # WASM::Bridge::FunctionExport::Methods::Conversion::ErrorSentinel: Value written to the guest when the callback returns `Err`
//!
//! ## Contract
//!
//! - Value written to the guest when the callback returns `Err`.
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
	/// Value written to the guest when the callback returns `Err`.
	pub(in crate::WASM::Bridge::FunctionExport) fn ErrorSentinel(signature:&FunctionSignature) -> Val {
		match signature.return_type.unwrap_or(ReturnType::Void) {
			ReturnType::I32 => Val::I32(-1),

			ReturnType::I64 => Val::I64(-1),

			ReturnType::F32 => Val::F32(0.0f32.to_bits()),

			ReturnType::F64 => Val::F64(0.0f64.to_bits()),

			ReturnType::String => Val::I32(0),

			ReturnType::Void => Val::I32(0),
		}
	}
}
