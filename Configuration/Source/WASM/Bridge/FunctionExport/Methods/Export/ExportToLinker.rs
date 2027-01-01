//! # WASM::Bridge::FunctionExport::Methods::Export::ExportToLinker: Export all registered functions to a WASMtime linker
//!
//! ## Contract
//!
//! - Export all registered functions to a WASMtime linker.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeFunctionExport {
	/// Export all registered functions to a WASMtime linker
	///
	/// # Errors
	///
	/// Returns an error when a registered function has no callback or
	/// `Linker::func_new` rejects the function.
	pub async fn ExportToLinker<T>(
		&self,

		linker: &mut Linker<T>,
	) -> Result<()>
	where
		T: Send + 'static, {
		if !self.config.auto_export {
			dev_log!("wasm", "auto_export is off; no host functions exported");

			return Ok(());
		}

		let mut Count = 0usize;

		let _ = self.registry.functions.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		dev_log!("wasm", "Exporting {} host functions to linker", Count);

		let Functions: Vec<(String, RegisteredHostFunction)> =
			self.registry.functions.range_cloned::<String, _>(..).collect();

		for (name, func) in &Functions {
			self.ExportSingleFunction(linker, name, func)?;
		}

		dev_log!("wasm", "All host functions exported to linker");

		Ok(())
	}
}

use std::sync::Arc;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use wasmtime::{Caller, Linker, Val};

use crate::{
	WASM::Bridge::{
		FunctionExport::{
			BridgeFunctionExport,
			Contract::RegisteredHostFunction::ContractRegisteredHostFunction as RegisteredHostFunction,
		},
		GuestMemory::{
			Constants::DefaultMemoryExport::Const as DefaultMemoryExport,
			Contract::GuestMemoryContext::ContractGuestMemoryContext as GuestMemoryContext,
		},
		HostBridge::{
			BridgeHostBridge as HostBridgeImpl,
			BridgeHostBridge as HostBridge,
			Contract::{
				Callback::HostFunctionCallback::CallbackHostFunctionCallback as HostFunctionCallback,
				Signature::{
					FunctionSignature::SignatureFunctionSignature as FunctionSignature,
					ParamType::SignatureParamType as ParamType,
					ReturnType::SignatureReturnType as ReturnType,
				},
			},
		},
	},
	dev_log,
};
