//! # Transport::Strategy::Request::RequestCorrelationId: correlation id reader
//!
//! ## Contract
//!
//! - `Fn(Request) -> String`: reads `correlationId`, `CorrelationId`,
//!   `correlation_id` and `CorrelationIdentifier` in that order; a non-string
//!   or absent value is ignored and a fresh UUID is used.
//!
//! ## Limits
//!
//! - Never uses a domain `id` field; two requests carrying the same handle
//!   cannot share a correlation id.

/// Returns the caller-supplied correlation id from a JSON request, or a fresh
/// UUID when the request carries none.
///
/// Reads `correlationId`, `CorrelationId`, `correlation_id` and
/// `CorrelationIdentifier` in that order; a non-string or absent value is
/// ignored. A generated UUID is used instead of a domain `id` field so two
/// requests carrying the same handle cannot share a correlation id.
pub(crate) fn Fn(Request:&[u8]) -> String {
	let Parsed = serde_json::from_slice::<serde_json::Value>(Request).ok();

	Parsed
		.as_ref()
		.and_then(|Value| {
			[
				"correlationId",
				"CorrelationId",
				"correlation_id",
				"CorrelationIdentifier",
			]
			.iter()
			.find_map(|Key| {
				Value
					.get(*Key)
					.and_then(serde_json::Value::as_str)
					.map(|Text| Text.to_string())
			})
		})
		.unwrap_or_else(|| uuid::Uuid::new_v4().to_string())
}
