//! # WASM::Bridge::FunctionExport::Support::JSONToI32: Convert a JSON value to a WASM scalar
//!
//! ## Contract
//!
//! - Convert a JSON value to a WASM scalar.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Convert a JSON number or boolean to an `i32`.
pub(in crate::WASM::Bridge::FunctionExport) fn Fn(
	value:&serde_json::Value,
) -> Result<i32> {

	match value {
		serde_json::Value::Number(n) => {
			match n.as_i64() {
				Some(i) => Ok(i as i32),

				None => {
					match n.as_f64() {
						Some(f) => Ok(f as i32),

						None => Err(anyhow::anyhow!("Invalid number value")),
					}
				},
			}
		},

		serde_json::Value::Bool(b) => Ok(if *b { 1 } else { 0 }),

		_ => {
			Err(anyhow::anyhow!(
				"expected a JSON number or boolean for i32, got {}",

				value
			))
		},
	}
}

use anyhow::Result;
