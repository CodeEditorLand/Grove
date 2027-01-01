//! # WASM::Bridge::FunctionExport::Methods::Export::ExportSingleFunction: Export a single function to the linker with the ABI its signature
//!
//! ## Contract
//!
//! - Export a single function to the linker with the ABI its signature.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BridgeFunctionExport {

	/// Export a single function to the linker with the ABI its signature
	/// declares.
	pub(in crate::WASM::Bridge::FunctionExport) fn ExportSingleFunction<T>(
		&self,

		linker:&mut Linker<T>,

		name:&str,

		func:&RegisteredHostFunction,
	) -> Result<()>
	where
		T: Send + 'static, {
		dev_log!("wasm", "Exporting function: {}", name);

		let callback = func.callback.ok_or_else(|| {
			anyhow::anyhow!("No callback available for function: {}", name)
		})?;

		let func_name = match &self.config.name_prefix {
			Some(prefix) => {
				format!("{}{}", prefix, name)
			},

			None => name.to_string(),
		};

		let func_name_for_debug = func_name.clone();

		let (Params, Results) =
			Self::WasmtimeTypesFromSignature(&func.signature);

		let WASMType =
			wasmtime::FuncType::new(linker.engine(), Params, Results);

		let Signature = func.signature.clone();

		let Stats = Arc::clone(&self.registry.functions);

		let StatsKey = name.to_string();

		let StatsEnabled = self.config.enable_stats;

		let AllocatorExport = self.config.guest_allocator.clone();

		let func_name_for_logging = func_name.clone();

		linker
			.func_new(
				"_host", // Module name for host functions

				&func_name,

				WASMType,

				move |mut caller:Caller<'_, T>,

				      args:&[Val],

				      results:&mut [Val]|
				      -> wasmtime::Result<()> {
					let Clock = Hosted::Time::System_Clock::New();

					let args_bytes = match Self::ConvertArgsFromGuest(
						&Signature,

						&mut caller,

						args,
					) {
						Ok(bytes) => bytes,

						Err(error) => {
							dev_log!(
								"wasm",

								"warn: argument conversion failed for \
								 function '{}': {}",
								func_name_for_logging,

								error
							);

							Self::RecordStats(
								&Stats,

								&StatsKey,

								StatsEnabled,

								Clock.Uptime().as_micros() as u64,

								true,
							);

							return Err(wasmtime::Error::msg(format!(
								"host function '{}' argument conversion \
								 failed: {}",
								func_name_for_logging, error
							)));
						},
					};

					let response_bytes = match callback(args_bytes) {
						Ok(bytes) => bytes,

						Err(error) => {
							dev_log!(
								"wasm",

								"[FunctionExport] Host function '{}' returned \
								 error: {}",
								func_name_for_logging,

								error
							);

							Self::RecordStats(
								&Stats,

								&StatsKey,

								StatsEnabled,

								Clock.Uptime().as_micros() as u64,

								true,
							);

							if let Some(slot) = results.get_mut(0) {
								*slot = Self::ErrorSentinel(&Signature);
							}

							return Ok(());
						},
					};

					let return_type =
						Signature.return_type.unwrap_or(ReturnType::Void);

					if matches!(return_type, ReturnType::Void) {
						let duration = Clock.Uptime();

						Self::RecordStats(
							&Stats,

							&StatsKey,

							StatsEnabled,

							duration.as_micros() as u64,

							false,
						);

						dev_log!(
							"wasm",

							"[FunctionExport] Host function '{}' executed \
							 successfully in {}µs",
							func_name_for_logging,

							duration.as_micros()
						);

						return Ok(());
					}

					let response:serde_json::Value =
						match serde_json::from_slice(&response_bytes) {
							Ok(value) => value,

							Err(error) => {
								dev_log!(
									"wasm",

									"warn: error deserializing response for \
								 function '{}': {}",
									func_name_for_logging,

									error
								);

								Self::RecordStats(
									&Stats,

									&StatsKey,

									StatsEnabled,

									Clock.Uptime().as_micros() as u64,

									true,
								);

								return Err(wasmtime::Error::msg(format!(
									"host function '{}' returned invalid JSON: {}",

									func_name_for_logging, error
								)));
							},
						};

					let converted = match Self::ConvertReturnForGuest(
						&return_type,

						&response,

						&mut caller,

						AllocatorExport.as_deref(),
					) {
						Ok(value) => value,

						Err(error) => {
							dev_log!(
								"wasm",

								"warn: return conversion failed for function \
								 '{}': {}",
								func_name_for_logging,

								error
							);

							Self::RecordStats(
								&Stats,

								&StatsKey,

								StatsEnabled,

								Clock.Uptime().as_micros() as u64,

								true,
							);

							return Err(wasmtime::Error::msg(format!(
								"host function '{}' return conversion failed: \
								 {}",
								func_name_for_logging, error
							)));
						},
					};

					if let Some(slot) = results.get_mut(0) {
						*slot = converted;
					}

					let duration = Clock.Uptime();

					Self::RecordStats(
						&Stats,

						&StatsKey,

						StatsEnabled,

						duration.as_micros() as u64,

						false,
					);

					dev_log!(
						"wasm",

						"[FunctionExport] Host function '{}' executed \
						 successfully in {}µs",
						func_name_for_logging,

						duration.as_micros()
					);

					Ok(())
				},
			)
			.map_err(|e| {
				dev_log!(
					"wasm",

					"warn: [FunctionExport] failed to wrap host function \
					 '{}': {}",
					func_name_for_debug,

					e
				);

				e
			})?;

		dev_log!(
			"wasm",

			"[FunctionExport] Host function '{}' registered successfully",

			func_name_for_debug
		);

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
			Contract::RegisteredHostFunction::ContractRegisteredHostFunction as RegisteredHostFunction,
			BridgeFunctionExport,
		},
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
