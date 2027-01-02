//! # WASM::Bridge::FunctionExport::Methods::Registration::RegisterFunction: Register a host function for export to WASM
//!
//! ## Contract
//!
//! - Register a host function for export to WASM.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeFunctionExport {
	/// Register a host function for export to WASM
	///
	/// # Errors
	///
	/// Returns an error when `max_functions` functions are already registered
	/// or the system clock is before the Unix epoch.
	pub async fn RegisterFunction(
		&self,

		name: &str,

		signature: FunctionSignature,

		callback: HostFunctionCallback,
	) -> Result<()> {
		dev_log!("wasm", "Registering host function for export: {}", name);

		// Check max function limit
		let mut Count = 0usize;

		let _ = self.registry.functions.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		if Count >= self.config.max_functions {
			return Err(anyhow::anyhow!(
				"Maximum number of exported functions reached: {}",
				self.config.max_functions
			));
		}

		let registered_at = Hosted::Time::Unix_Millis::Checked(
			Hosted::Time::System_Clock::System_Clock::System_Time_Now(),
		)
		.map(|Millis| Millis / 1000)
		.ok_or_else(|| {
			anyhow::anyhow!("system clock is before the Unix epoch")
		})?;

		let _ = self.registry.functions.insert(
			name.to_string(),
			RegisteredHostFunction {
				callback: Some(callback),
				name: name.to_string(),
				registered_at,
				signature,
				stats: FunctionStatsRow::From_Body(
					format!("Grove.FunctionStats/{name}"),
					FunctionStats::default(),
				),
			},
		);

		dev_log!("wasm", "Host function registered for WASM export: {}", name);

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
			Contract::{
				FunctionStats::{
					ContractFunctionStats as FunctionStats,
					FunctionStatsRow,
				},
				RegisteredHostFunction::ContractRegisteredHostFunction as RegisteredHostFunction,
			},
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
