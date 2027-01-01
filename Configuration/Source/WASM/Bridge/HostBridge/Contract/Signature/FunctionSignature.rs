//! # WASM::Bridge::HostBridge::Contract::Signature::FunctionSignature: function signature
//!
//! ## Contract
//!
//! - `SignatureFunctionSignature`: name, parameter types, optional return type
//!   and async flag.
//!
//! ## Limits
//!
//! - Describes the ABI only; carries no callback.

/// Function signature information
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SignatureFunctionSignature {
	/// Function name
	pub name: String,

	/// Parameter types
	pub param_types: Vec<ParamType>,

	/// Return type
	pub return_type: Option<ReturnType>,

	/// Whether this is an async function
	pub is_async: bool,
}

use super::{
	ParamType::SignatureParamType as ParamType,
	ReturnType::SignatureReturnType as ReturnType,
};
