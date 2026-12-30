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

/// Borrowed probe of the one top-level field this reader needs.
///
/// Deserialising only `method` skips every other field (including large
/// `arguments` trees) without allocating a `serde_json::Value` for the whole
/// request.
#[derive(serde::Deserialize)]
struct MethodProbe {

	#[serde(default)]
	method:Option<String>,
}

/// Returns the JSON `method` field of a request, or `transport:send` when the
/// request is not a JSON object with a string `method`.
///
/// The fast path deserialises only the `method` field. A request the probe
/// rejects (malformed JSON, non-string `method`, duplicate keys or a
/// non-object root) falls back to the original whole-value read so the
/// accepted inputs and the default stay identical.
pub(crate) fn Fn(Request:&[u8]) -> String {

	if let Ok(Probe) = serde_json::from_slice::<MethodProbe>(Request) {
		return Probe.method.unwrap_or_else(|| "transport:send".to_string());
	}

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
