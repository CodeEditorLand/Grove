//! # WASM::Bridge::HostBridge::Contract::Signature::ReturnType: return types
//!
//! ## Contract
//!
//! - `SignatureReturnType`: `I32`, `I64`, `F32`, `F64`, `String` and `Void`.
//! - `String` is the host-function string-return ABI: the exported wrapper
//!   returns an `i32` pointer to a length-prefixed guest string allocated
//!   through `__grove_alloc`.
//!
//! ## Limits
//!
//! - No structured return values.

/// Return types for WASM functions
#[derive(
	Debug, Clone, Copy, serde::Serialize, serde::Deserialize, PartialEq, Eq,
)]
pub enum SignatureReturnType {
	/// 32-bit signed integer return type
	I32,

	/// 64-bit signed integer return type
	I64,

	/// 32-bit floating point return type
	F32,

	/// 64-bit floating point return type
	F64,

	/// UTF-8 string return type: the exported wrapper returns an `i32`
	/// pointer to a length-prefixed guest string allocated through the
	/// guest's `__grove_alloc` export.
	String,

	/// No return value (void)
	Void,
}
