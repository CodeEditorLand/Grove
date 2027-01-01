//! # WASM::Bridge::FunctionExport::Support::JSONToF64: Convert a JSON value to a WASM scalar
//!
//! ## Contract
//!
//! - Convert a JSON value to a WASM scalar.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Convert a JSON number or boolean to an `f64`.
pub(in crate::WASM::Bridge::FunctionExport) fn Fn(
	value:&serde_json::Value,
) -> Result<f64> {

	match value {
		serde_json::Value::Number(n) => {
			n.as_f64().ok_or_else(|| anyhow::anyhow!("Invalid number value"))
		},

		serde_json::Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),

		_ => {
			Err(anyhow::anyhow!(
				"expected a JSON number or boolean for f64, got {}",

				value
			))
		},
	}
}

use anyhow::Result;
