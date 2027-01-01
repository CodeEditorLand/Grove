//! # WASM::Bridge::FunctionExport::Methods::Conversion::ErrorSentinel: Value written to the guest when the callback returns `Err`
//!
//! ## Contract
//!
//! - Value written to the guest when the callback returns `Err`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeFunctionExport {

	/// Value written to the guest when the callback returns `Err`.
	pub(in crate::WASM::Bridge::FunctionExport) fn ErrorSentinel(
		signature:&FunctionSignature,
	) -> Val {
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

use std::sync::Arc;

use anyhow::Result;

use serde::{Deserialize, Serialize};

use wasmtime::{Caller, Linker, Val};

use crate::{
	WASM::Bridge::{
		FunctionExport::BridgeFunctionExport,
		GuestMemory::{
			Constants::DefaultMemoryExport::Const as DefaultMemoryExport,
			Contract::GuestMemoryContext::ContractGuestMemoryContext as GuestMemoryContext,
		},
		HostBridge::{
			Contract::{
				Callback::HostFunctionCallback::CallbackHostFunctionCallback as HostFunctionCallback,
				Signature::{
					FunctionSignature::SignatureFunctionSignature as FunctionSignature,
					ParamType::SignatureParamType as ParamType,
					ReturnType::SignatureReturnType as ReturnType,
				},
			},
			BridgeHostBridge as HostBridgeImpl,
			BridgeHostBridge as HostBridge,
		},
	},
	dev_log,
};
