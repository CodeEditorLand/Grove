//! # WASM::Bridge::FunctionExport::Contract::RegisteredHostFunction: registry entry
//!
//! ## Contract
//!
//! - `ContractRegisteredHostFunction`: name, signature, optional callback,
//!   registration timestamp and call statistics.
//!
//! ## Limits
//!
//! - Internal to the function-export module.

/// Registered host function with metadata
#[derive(Debug, Clone)]
pub(in crate::WASM::Bridge::FunctionExport) struct ContractRegisteredHostFunction
{
	/// Function name
	pub(in crate::WASM::Bridge::FunctionExport) name: String,

	/// Function signature
	pub(in crate::WASM::Bridge::FunctionExport) signature: FunctionSignature,

	/// Synchronous callback
	pub(in crate::WASM::Bridge::FunctionExport) callback:
		Option<HostFunctionCallback>,

	/// Registration timestamp
	pub(in crate::WASM::Bridge::FunctionExport) registered_at: u64,

	/// Call statistics
	pub(in crate::WASM::Bridge::FunctionExport) stats: FunctionStatsRow,
}

use crate::WASM::Bridge::{
	FunctionExport::Contract::FunctionStats::{
		ContractFunctionStats as FunctionStats,
		FunctionStatsRow,
	},
	HostBridge::Contract::{
		Callback::HostFunctionCallback::CallbackHostFunctionCallback as HostFunctionCallback,
		Signature::FunctionSignature::SignatureFunctionSignature as FunctionSignature,
	},
};
