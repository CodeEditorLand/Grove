//! # WASM::Bridge::HostBridge::Codec::UnmarshalReturn: unmarshal a return value
//!
//! ## Contract
//!
//! - `Fn(val) -> Result<Bytes>`: converts an `I32`, `I64`, `F32` or `F64`
//!   return value to JSON bytes.
//!
//! ## Limits
//!
//! - Returns an error for any other value type or when JSON serialization
//!   fails.

/// Unmarshal return values from WASM function call
///
/// # Errors
///
/// Returns an error when the value is not one of `I32`, `I64`, `F32` or `F64`
/// or JSON serialization fails.
pub fn Fn(val:wasmtime::Val) -> Result<Bytes> {

	match val {
		wasmtime::Val::I32(i) => Ok(Bytes::from(serde_json::to_string(&i)?)),

		wasmtime::Val::I64(i) => Ok(Bytes::from(serde_json::to_string(&i)?)),

		wasmtime::Val::F32(f) => {
			Ok(Bytes::from(serde_json::to_string(&f32::from_bits(f))?))
		},

		wasmtime::Val::F64(f) => {
			Ok(Bytes::from(serde_json::to_string(&f64::from_bits(f))?))
		},

		_ => Err(anyhow::anyhow!("Unsupported return type")),
	}
}

use anyhow::Result;

use bytes::Bytes;
