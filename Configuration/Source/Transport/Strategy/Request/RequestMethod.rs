//! # Transport::Strategy::Request::RequestMethod: method reader
//!
//! ## Contract
//!
//! - `Fn(Request) -> String`: returns the JSON `method` field, or
//!   `transport:send` when the request is not a JSON object with a string
//!   `method`.
//!
//! ## Limits
//!
//! - String `method` fields only.

/// Returns the JSON `method` field of a request, or `transport:send` when the
/// request is not a JSON object with a string `method`.
pub(crate) fn Fn(Request:&[u8]) -> String {

	serde_json::from_slice::<serde_json::Value>(Request)
		.ok()
		.and_then(|Value| {
			Value
				.get("method")
				.and_then(serde_json::Value::as_str)
				.map(|Text| Text.to_string())
		})
		.unwrap_or_else(|| "transport:send".to_string())
}
