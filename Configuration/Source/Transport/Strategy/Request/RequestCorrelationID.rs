//! # Transport::Strategy::Request::RequestCorrelationID: correlation id reader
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

/// Probe of only the four correlation-id spellings this reader accepts.
///
/// Deserialising just those fields skips every other field (including large
/// `arguments` trees) without allocating a `serde_json::Value` for the whole
/// request.
#[derive(serde::Deserialize)]
struct CorrelationProbe {
	#[serde(default, rename = "correlationId")]
	correlation_id:Option<String>,

	#[serde(default, rename = "CorrelationId")]
	correlation_id_pascal:Option<String>,

	#[serde(default, rename = "correlation_id")]
	correlation_id_snake:Option<String>,

	#[serde(default, rename = "CorrelationIdentifier")]
	correlation_identifier:Option<String>,
}

/// Returns the caller-supplied correlation id from a JSON request, or a fresh
/// UUID when the request carries none.
///
/// Reads `correlationId`, `CorrelationId`, `correlation_id` and
/// `CorrelationIdentifier` in that order; a non-string or absent value is
/// ignored. A generated UUID is used instead of a domain `id` field so two
/// requests carrying the same handle cannot share a correlation id.
///
/// The fast path deserialises only those four fields. A request the probe
/// rejects (malformed JSON, a non-string value on any of the four keys,
/// duplicate keys or a non-object root) falls back to the original
/// whole-value read so a non-string value on one spelling still lets a later
/// spelling supply the id.
pub(crate) fn Fn(Request:&[u8]) -> String {
	if let Ok(Probe) = serde_json::from_slice::<CorrelationProbe>(Request) {
		if let Some(Text) = Probe
			.correlation_id
			.or(Probe.correlation_id_pascal)
			.or(Probe.correlation_id_snake)
			.or(Probe.correlation_identifier)
		{
			return Text;
		}

		return uuid::Uuid::new_v4().to_string();
	}

	serde_json::from_slice::<serde_json::Value>(Request)
		.ok()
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
