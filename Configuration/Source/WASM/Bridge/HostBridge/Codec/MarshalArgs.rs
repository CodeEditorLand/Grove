//! # WASM::Bridge::HostBridge::Codec::MarshalArgs: marshal without guest memory
//!
//! ## Contract
//!
//! - `Fn(args) -> Result<Vec<wasmtime::Val>>`: maps JSON numbers, booleans and
//!   null to `wasmtime::Val`; refuses strings and structured values.
//!
//! ## Limits
//!
//! - No guest memory: strings and structured values must use
//!   `MarshalArgsWithGuest`.

/// Marshal arguments for WASM function call
///
/// This variant has no guest memory to allocate into: it accepts numbers,
/// booleans and null, and refuses strings and structured values. Use
/// [`MarshalArgsWithGuest`] when a guest `Store`/`Caller` is available.
///
/// # Errors
///
/// Returns an error when an argument is not valid JSON, is a string or a
/// structured value, or is a number that cannot be represented.
pub fn Fn(args:Vec<Bytes>) -> Result<Vec<wasmtime::Val>> {

	args.iter()
		.map(|bytes| {
			match {
				let Eliminated:serde_json::Value =
					serde_json::from_slice(bytes)?;

				Eliminated
			} {
				serde_json::Value::Number(n) => {
					match n.as_i64() {
						Some(i) => Ok(wasmtime::Val::I32(i as i32)),

						None => {
							match n.as_f64() {
								Some(f) => Ok(wasmtime::Val::F64(f.to_bits())),

								None => {
									Err(anyhow::anyhow!("Invalid number value"))
								},
							}
						},
					}
				},

				serde_json::Value::Bool(B) => {
					Ok(wasmtime::Val::I32(if B { 1 } else { 0 }))
				},

				serde_json::Value::Null => Ok(wasmtime::Val::I32(0)),

				serde_json::Value::String(_) => {
					Err(anyhow::anyhow!(
						"Unsupported argument type string: MarshalArgs has no \
						 guest memory; use MarshalArgsWithGuest to allocate \
						 the string in the guest"
					))
				},

				Other => {
					Err(anyhow::anyhow!(
						"Unsupported argument type {}: MarshalArgs has no \
						 guest memory; use MarshalArgsWithGuest to allocate \
						 structured values in the guest",
						Other
					))
				},
			}
		})
		.collect()
}

use anyhow::Result;

use bytes::Bytes;
