//! # WASM::Bridge::FunctionExport::Methods::Registration::RegisterFunction: Register a host function for export to WASM
//!
//! ## Contract
//!
//! - Register a host function for export to WASM.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register a host function for export to WASM
	///
	/// # Errors
	///
	/// Returns an error when `max_functions` functions are already registered
	/// or the system clock is before the Unix epoch.
	pub async fn RegisterFunction(
		&self,

		name:&str,

		signature:FunctionSignature,

		callback:HostFunctionCallback,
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
			Hosted::Time::System_Clock::System_Time_Now(),
		)
		.map(|Millis| Millis / 1000)
		.ok_or_else(|| {
			anyhow::anyhow!("system clock is before the Unix epoch")
		})?;

		let _ = self.registry.functions.insert(
			name.to_string(),

			RegisteredHostFunction {
				callback:Some(callback),
				name:name.to_string(),
				registered_at,
				signature,
				stats:FunctionStats::default(),
			},
		);

		dev_log!("wasm", "Host function registered for WASM export: {}", name);

		Ok(())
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
			Contract::{
				FunctionStats::Struct as FunctionStats,
				RegisteredHostFunction::Struct as RegisteredHostFunction,
			},
			Struct,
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
