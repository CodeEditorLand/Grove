//! # WASM::Bridge::HostBridge::Contract::Function: host function definition
//!
//! ## Contract
//!
//! - `ContractFunction`: name, signature, optional sync callback and optional
//!   async callback.
//!
//! ## Limits
//!
//! - At most one of the callbacks is set by the bridge's registration methods.
//! - Classification: operational mechanism payload (host-function registration
//!   record carrying the optional fn-pointer callbacks and signature), not a
//!   Container row; `BridgeHostBridge` stores it in its live registry.

/// Host function definition
#[derive(Debug)]
pub struct ContractFunction {
	/// Function name
	pub name: String,

	/// Function signature
	pub signature: FunctionSignature,

	/// Synchronous callback - not serializable (skip serde derive)
	pub callback: Option<HostFunctionCallback>,

	/// Async callback - not serializable (skip serde derive)
	pub async_callback: Option<AsyncHostFunctionCallback>,
}

use super::{
	Callback::{
		AsyncHostFunctionCallback::CallbackAsyncHostFunctionCallback as AsyncHostFunctionCallback,
		HostFunctionCallback::CallbackHostFunctionCallback as HostFunctionCallback,
	},
	Signature::FunctionSignature::SignatureFunctionSignature as FunctionSignature,
};
