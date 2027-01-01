//! # WASM::Bridge::FunctionExport::Contract::HostFunctionRegistry: function registry
//!
//! ## Contract
//!
//! - `ContractHostFunctionRegistry`: registered host functions keyed by name,
//!   plus the associated host bridge handle.
//!
//! ## Limits
//!
//! - The `bridge` handle is stored but never used.

/// Host function registry for WASM exports
pub struct ContractHostFunctionRegistry {
	/// Registered host functions
	pub(in crate::WASM::Bridge::FunctionExport) functions:
		Arc<BBTreeMap<String, RegisteredHostFunction>>,

	/// Associated host bridge
	pub(in crate::WASM::Bridge::FunctionExport) bridge: Arc<HostBridge>,
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use crate::WASM::Bridge::{
	FunctionExport::Contract::{
		FunctionStats::ContractFunctionStats as FunctionStats,
		RegisteredHostFunction::ContractRegisteredHostFunction as RegisteredHostFunction,
	},
	HostBridge::BridgeHostBridge as HostBridge,
};
