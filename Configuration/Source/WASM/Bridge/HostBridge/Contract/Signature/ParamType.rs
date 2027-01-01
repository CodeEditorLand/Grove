//! # WASM::Bridge::HostBridge::Contract::Signature::ParamType: parameter types
//!
//! ## Contract
//!
//! - `SignatureParamType`: `I32`, `I64`, `F32`, `F64`, `Ptr` and `Length`.
//!
//! ## Limits
//!
//! - A `Ptr` immediately followed by `Length` forms one UTF-8 string argument.

/// Parameter types for WASM functions
#[derive(
	Debug, Clone, Copy, serde::Serialize, serde::Deserialize, PartialEq, Eq,
)]
pub enum SignatureParamType {
	/// 32-bit signed integer parameter
	I32,

	/// 64-bit signed integer parameter
	I64,

	/// 32-bit floating point parameter
	F32,

	/// 64-bit floating point parameter
	F64,

	/// Pointer to memory. A `Ptr` immediately followed by a `Length` parameter
	/// forms one UTF-8 string argument for the exported host-function wrapper.
	Ptr,

	/// Length parameter following a pointer.
	Length,
}
